#!/usr/bin/env python3
"""Continuously display admitted graph snapshots rendered by native EGL/GLES3."""
import argparse
import sys

import native
import terminal


class GpuDesktop:
    def __init__(self, path, render, interval=1000):
        self.render = render
        import tkinter as tk
        self.photo = tk.PhotoImage
        self.path, self.interval = path, interval
        self.root = tk.Tk()
        self.root.title('Ozma Graph · GPU')
        self.label = tk.Label(self.root, background='#111923')
        self.label.pack(fill='both', expand=True)
        self.image = None
        self.pinned = None
        self.revision = -1
        self.content = None
        self.frames = 0
        self.camera = (1., 0., 0.)
        self.pending = None
        self.root.bind('<ButtonPress-1>', self.press)
        self.root.bind('<B1-Motion>', self.move)
        self.root.bind('<Button-4>', lambda _: self.zoom(1.2))
        self.root.bind('<Button-5>', lambda _: self.zoom(1/1.2))
        self.root.bind('<MouseWheel>', lambda e: self.zoom(1.2 if e.delta > 0 else 1/1.2))
        self.refresh()

    def press(self, event):
        self.origin = (event.x_root, event.y_root, self.camera)

    def move(self, event):
        if not hasattr(self, 'origin'):
            return
        x, y, (zoom, dx, dy) = self.origin
        self.camera = (zoom, dx+2*(event.x_root-x)/native.W, dy-2*(event.y_root-y)/native.H)
        self.request()

    def zoom(self, factor):
        self.camera = (min(10, max(.2, self.camera[0]*factor)), *self.camera[1:])
        self.request()

    def request(self):
        if self.pending is None:
            self.pending = self.root.after(16, self.redraw)

    def redraw(self):
        self.pending = None
        self.refresh(schedule=False)

    def clear(self):
        self.image = None
        self.label.configure(image='', text='Snapshot unavailable.', fg='#9aa4b2', font=('TkDefaultFont', 14))

    def refresh(self, schedule=True):
        try:
            snapshot = terminal.read_snapshot(self.path, True)
            key = (snapshot['source'], snapshot['aperture']['id'], snapshot['aperture']['scope'], snapshot['aperture']['generation'])
            content = repr(snapshot)
            if self.pinned is not None and (key != self.pinned or snapshot['revision'] < self.revision or (snapshot['revision'] == self.revision and content != self.content)):
                raise ValueError('snapshot regression')
            ppm = self.render(snapshot, self.camera)
            self.image = self.photo(data=ppm, format='PPM')
            self.label.configure(image=self.image, text='')
            self.pinned, self.revision, self.content = key, snapshot['revision'], content
            self.frames += 1
        except Exception:
            self.clear()
        if schedule:
            self.root.after(self.interval, self.refresh)

    def run(self):
        self.root.mainloop()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snapshot')
    parser.add_argument('--interval', type=int, default=1000)
    parser.add_argument('--smoke', action='store_true')
    parser.add_argument('--benchmark', action='store_true', help='measure 30 synthetic drag updates in a native window')
    args = parser.parse_args(argv)
    if not 100 <= args.interval <= 5000:
        parser.error('interval must be 100–5000 ms')
    try:
        with native.renderer() as render:
            return present(args, render)
    except Exception as exc:
        print(f'gpu desktop: {exc}', file=sys.stderr)
        return 1

def present(args, render):
    app = GpuDesktop(args.snapshot, render, args.interval)
    try:
        if args.benchmark:
            import json
            import time
            import statistics
            app.root.update()
            app.root.event_generate('<ButtonPress-1>', x=100, y=100)
            times = []
            for step in range(30):
                started = time.perf_counter()
                before = app.frames
                app.root.event_generate('<B1-Motion>', x=100+step*2, y=100+step)
                while app.pending is not None:
                    app.root.tk.dooneevent(0)
                app.root.update_idletasks()
                if app.frames <= before or app.image is None:
                    raise RuntimeError('GPU motion frame failed')
                times.append((time.perf_counter()-started)*1000)
            if app.camera[1] == 0:
                raise RuntimeError('input did not move camera')
            print(json.dumps({'frames': len(times), 'medianMs': statistics.median(times), 'p95Ms': sorted(times)[28]}))
        elif args.smoke:
            app.root.update()
            app.refresh()
            app.root.update()
            if app.image is None or app.frames < 2:
                raise RuntimeError('GPU frame unavailable')
        else:
            app.run()
        return 0
    finally:
        if args.smoke or args.benchmark:
            app.root.destroy()


if __name__ == '__main__':
    sys.exit(main())
