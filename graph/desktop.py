#!/usr/bin/env python3
"""Native, read-only desktop viewer for an admitted local graph snapshot."""
import argparse
import math
import sys

import terminal


class GraphView:
    """Canvas renderer with deterministic positions keyed by graph identity."""
    def __init__(self, canvas):
        self.canvas = canvas
        self.snapshot = None
        self.positions = {}
        self.zoom = 1.0
        self.offset = [0.0, 0.0]
        self.selected = None

    def clear(self, message='Snapshot unavailable.'):
        self.snapshot = None
        self.positions.clear()
        self.selected = None
        self.canvas.delete('all')
        self.canvas.create_text(24, 24, anchor='nw', text=message, fill='#9aa4b2', font=('TkDefaultFont', 14), tags='status')

    def update(self, snapshot):
        key = (snapshot['source'], snapshot['aperture']['id'], snapshot['aperture']['scope'], snapshot['aperture']['generation'])
        old_key = self._key(self.snapshot) if self.snapshot else None
        if old_key != key:
            self.positions.clear()
            self.selected = None
        self.snapshot = snapshot
        nodes = snapshot['graph']['nodes']
        # Stable identity-derived ring layout; retain coordinates for existing IDs.
        for node in nodes:
            ident = node['id']
            if ident not in self.positions:
                # Hash identity, not input order, so adding a node doesn't move others.
                value = 2166136261
                for char in ident:
                    value = ((value ^ ord(char)) * 16777619) & 0xffffffff
                angle = 2 * math.pi * (value / 2**32) - math.pi / 2
                radius = 150 + (value % 4) * 35
                self.positions[ident] = (radius * math.cos(angle), radius * math.sin(angle))
        valid = {n['id'] for n in nodes}
        self.positions = {k: v for k, v in self.positions.items() if k in valid}
        self.draw()

    @staticmethod
    def _key(s):
        return (s['source'], s['aperture']['id'], s['aperture']['scope'], s['aperture']['generation'])

    def draw(self):
        c = self.canvas
        c.delete('all')
        if self.snapshot is None:
            return
        w, h = max(c.winfo_width(), 600), max(c.winfo_height(), 400)
        nodes = self.snapshot['graph']['nodes']
        def xy(ident):
            x, y = self.positions[ident]
            return w / 2 + self.offset[0] + x * self.zoom, h / 2 + self.offset[1] + y * self.zoom
        for edge in self.snapshot['graph']['edges']:
            x1, y1 = xy(edge['source']); x2, y2 = xy(edge['target'])
            c.create_line(x1, y1, x2, y2, fill='#61758b', width=2, arrow='last', tags='edge')
            c.create_text((x1+x2)/2, (y1+y2)/2, text=terminal.clean(edge['kind'], 50), fill='#aab7c5', font=('TkDefaultFont', 9), tags='edge-label')
        for n in nodes:
            x, y = xy(n['id']); r = 54 * self.zoom
            active = n['id'] == self.selected
            c.create_oval(x-r, y-r, x+r, y+r, fill='#315b73' if active else '#20394e', outline='#72d4c1' if active else '#4b8292', width=3 if active else 2, tags=('node', 'node:'+n['id']))
            lines = [terminal.clean(n['label'], 48), terminal.clean(n['kind'], 32)]
            if isinstance(n.get('state'), str): lines.append(terminal.clean(n['state'], 32))
            m = n.get('metrics')
            if isinstance(m, dict): lines.append('run {} · queue {} · {}'.format(m['running'], m['queued'], m['attempts']))
            c.create_text(x, y, text='\n'.join(lines), fill='white', font=('TkDefaultFont', max(7, int(9*self.zoom))), justify='center', width=110*self.zoom, tags=('node', 'node:'+n['id']))
        c.create_text(12, 10, anchor='nw', fill='#c8d2dc', text='revision {} · {} · {} nodes / {} edges'.format(self.snapshot['revision'], terminal.clean(self.snapshot['aperture']['scope']), len(nodes), len(self.snapshot['graph']['edges'])), tags='status')


class Desktop:
    def __init__(self, path, watch):
        import tkinter as tk
        self.path, self.watch = path, watch
        self.root = tk.Tk()
        self.root.title('Ozma Graph')
        self.root.geometry('1000x700')
        self.canvas = tk.Canvas(self.root, background='#111923', highlightthickness=0)
        self.canvas.pack(fill='both', expand=True)
        self.view = GraphView(self.canvas)
        self.view.clear('Waiting for admitted snapshot…')
        self._drag = None
        self._last = None
        self.canvas.bind('<Configure>', lambda _: self.view.draw() if self.view.snapshot else None)
        self.canvas.bind('<ButtonPress-1>', self._press)
        self.canvas.bind('<B1-Motion>', self._move)
        self.canvas.bind('<ButtonRelease-1>', self._release)
        self.canvas.bind('<MouseWheel>', self._wheel)
        self.canvas.bind('<Button-4>', lambda e: self._zoom(e, 1.1))
        self.canvas.bind('<Button-5>', lambda e: self._zoom(e, 1/1.1))
        self.refresh()

    def _press(self, event):
        self._drag = (event.x, event.y, self.view.offset[:])
        items = self.canvas.find_withtag('current')
        self._pressed = next((tag[5:] for item in items for tag in self.canvas.gettags(item) if tag.startswith('node:')), None)

    def _move(self, event):
        if self._drag:
            self.view.offset = [self._drag[2][0] + event.x-self._drag[0], self._drag[2][1] + event.y-self._drag[1]]
            self.view.draw()

    def _release(self, event):
        if self._drag and abs(event.x-self._drag[0])+abs(event.y-self._drag[1]) < 5:
            self.view.selected = getattr(self, '_pressed', None)
            self.view.draw()
        self._drag = None

    def _zoom(self, event, factor):
        self.view.zoom = min(2.5, max(.45, self.view.zoom*factor))
        self.view.draw()

    def _wheel(self, event):
        self._zoom(event, 1.1 if event.delta > 0 else 1/1.1)

    def refresh(self):
        try:
            s = terminal.read_snapshot(self.path, self.watch)
            key = GraphView._key(s)
            previous = self._last
            if previous:
                if key != GraphView._key(previous) or s['revision'] < previous['revision'] or (s['revision'] == previous['revision'] and s != previous):
                    raise ValueError('snapshot changed')
            self._last=s
            self.view.update(s)
        except Exception:
            self.view.clear()
        if self.watch:
            self.root.after(1000, self.refresh)

    def run(self):
        self.root.mainloop()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snapshot', nargs='?')
    parser.add_argument('--rift', action='store_true', help='play Rift Station inside the native Studio host')
    parser.add_argument('--watch', action='store_true')
    parser.add_argument('--smoke', action='store_true', help='open and close a native window (for display-server smoke tests)')
    args = parser.parse_args(argv)
    if args.rift:
        if args.snapshot or args.watch:
            parser.error('Rift Station runs in its own local world')
        from rift import play
        return play(args.smoke)
    if not args.snapshot:
        parser.error('supply a snapshot or --rift')
    try:
        snapshot = terminal.read_snapshot(args.snapshot, args.watch)
    except Exception as exc:
        print('Snapshot unavailable: ' + str(exc), file=sys.stderr)
        return 1
    if args.smoke:
        app = Desktop(args.snapshot, args.watch)
        app.root.update()
        if not app.view.snapshot or len(app.canvas.find_withtag('node')) != 2 * len(snapshot['graph']['nodes']):
            raise RuntimeError('native graph failed to render')
        app.root.destroy()
        return 0
    app = Desktop(args.snapshot, args.watch)
    app.run()
    return 0


if __name__ == '__main__':
    sys.exit(main())
