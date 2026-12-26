"""Optional smoke test: run from graph/ after npm run build with Playwright Firefox."""
import json
import os
from pathlib import Path
import subprocess
from playwright.sync_api import expect, sync_playwright


def smoke():
    server = subprocess.Popen(['node', 'serve.mjs'], env=dict(os.environ, PORT='0'),
                              stdout=subprocess.PIPE, text=True)
    try:
        url = server.stdout.readline().strip().split()[-1]
        with sync_playwright() as p:
            chromium = os.environ.get('OZMA_TEST_CHROMIUM')
            browser = p.chromium.launch(executable_path=chromium) if chromium else p.firefox.launch()
            page = browser.new_page()
            errors = []
            page.on('pageerror', lambda error: errors.append(error))
            page.goto(url)
            find = page.locator
            snapshot = 'examples/ozmaspan.snapshot.json'
            traversal = 'examples/ozmaspan.traversal.json'
            find('#open').set_input_files(snapshot)
            expect(find('#source')).to_contain_text('demo')
            upload, edge, info = find('#bindTraversal'), find('#visitEdge'), find('#visitInfo')
            upload.set_input_files(traversal)
            expect(info).to_contain_text('v1')
            expect(edge).to_be_visible()
            image = edge.evaluate('c => c.toDataURL()')
            find('#visit').press('ArrowDown')
            expect(info).to_contain_text('inferred')
            assert image != edge.evaluate('c => c.toDataURL()')
            find('#nextVisit').click()
            expect(info).to_contain_text('failed')
            find('#prevVisit').click()
            expect(info).to_contain_text('v2')
            find('#clearVisits').click()
            expect(edge).to_be_hidden()
            upload.set_input_files(traversal)
            expect(edge).to_be_visible()
            upload.set_input_files(snapshot)
            expect(find('#status')).to_contain_text('rejected')
            expect(edge).to_be_hidden()
            upload.set_input_files(traversal)
            expect(edge).to_be_visible()
            find('#example').click()
            expect(find('#visitPanel')).to_be_hidden()
            expect(info).to_have_text('')

            partial = 'examples/ozmaspan.partial.json'
            frame = json.loads(Path(snapshot).read_text())
            frame['graph']['edges'].append(frame['graph']['edges'][0])
            evidence = json.loads(Path(partial).read_text())
            evidence['visits'][0]['edgeIndex'] = 3

            def file(value):
                return dict(name='input.json', mimeType='application/json', buffer=json.dumps(value).encode())

            def svg():
                with page.expect_download() as download:
                    find('#exportSvg').click()
                return download.value.path().read_bytes()

            find('#open').set_input_files(file(frame))
            expect(upload).to_be_enabled()
            expect(find('#source')).to_contain_text('demo')
            before = svg()
            upload.set_input_files(file(evidence))
            expect(info).to_contain_text('Partial traversal')
            expect(info).to_contain_text('Unknown gap')
            expect(info).to_contain_text('edge index 3')
            expect(edge).to_be_visible()
            assert svg() == before
            check = find('#records button').filter(has_text='Check')
            summary = 'Partial traversal · 2 supplied visits · 1 with missing predecessors'
            expect(check).to_contain_text(summary)
            check.focus()
            check.press('Enter')
            expect(check).to_be_focused()
            expect(find('#inspector')).to_contain_text(summary)
            find('#nextVisit').click()
            expect(info).to_contain_text('Partial traversal')
            expect(info).not_to_contain_text('Unknown gap')
            expect(info).to_contain_text('Predecessors: v1')
            evidence['visits'][0]['payload'] = 'private-canary'
            upload.set_input_files(file(evidence))
            expect(find('#status')).to_contain_text('rejected')
            assert 'private-canary' not in page.content()
            expect(info).to_have_text('')
            expect(edge).to_be_hidden()
            expect(check).not_to_contain_text('supplied visit')
            expect(find('#inspector')).not_to_contain_text('supplied visit')

            large = json.loads(Path(snapshot).read_text())
            large['graph']['nodes'].extend(dict(id=f'x{i}', label=f'Extra {i}', kind='step') for i in range(100))
            find('#open').set_input_files(file(large))
            expect(find('#records button')).to_have_count(100)
            expect(find('#recordSummary')).to_contain_text('3 omitted by list limit')
            find('#search').fill('Extra 99')
            expect(find('#recordSummary')).to_have_text('1 of 1 shown · 102 filtered out')
            expect(find('#records button')).to_have_count(1)

            # Revoke a live frame, including a read still pending when the owner clears it.
            page.add_init_script('window.EventSource = class extends EventTarget { constructor(){super();window.stream=this} close(){} }')
            page.goto(url + '#live=' + 'a'*64)
            page.reload()
            find('#connect').click()

            def emit(event):
                page.evaluate('([type,data]) => window.stream.dispatchEvent(new MessageEvent(type,{data}))',
                              [event, json.dumps(frame)])

            # Keep focus on the same record across a refresh, independent of selection.
            original = frame
            frame = large
            emit('snapshot')
            buttons = find('#records button')
            buttons.first.press('Enter')
            page.keyboard.press('Tab')
            expect(buttons.nth(1)).to_be_focused()
            nodes = frame['graph']['nodes']
            nodes[1]['label'] = 'Renamed'
            nodes.insert(90, nodes.pop(1))
            frame['revision'] += 1
            emit('snapshot')
            expect(buttons.nth(90)).to_be_focused()
            expect(find('#inspector')).to_contain_text('Submit')
            page.keyboard.press('Space')
            nodes.append(nodes.pop(90))
            frame['revision'] += 1
            emit('snapshot')
            expect(find('#search')).to_be_focused()
            expect(find('#recordSummary')).to_contain_text('Selection outside list')
            page.keyboard.type('Renamed')
            expect(buttons).to_have_count(1)
            expect(buttons).to_have_attribute('aria-pressed', 'true')
            expect(find('#inspector')).to_contain_text('Renamed')
            emit('clear')
            frame = original

            emit('snapshot')
            upload.set_input_files(partial)
            expect(info).to_contain_text('Unknown gap')
            emit('clear')
            expect(upload).to_be_disabled()
            expect(info).to_have_text('')
            expect(edge).to_be_hidden()
            expect(find('#visit option')).to_have_count(0)
            emit('snapshot')
            page.evaluate('''() => {
              const read=File.prototype.text;
              File.prototype.text=function(){
                const text=read.call(this);
                return new Promise(resolve=>{window.finish=async()=>resolve(await text)});
              };
            }''')
            upload.set_input_files(partial)
            emit('clear')
            emit('snapshot')
            page.evaluate('() => window.finish()')
            expect(upload).to_be_enabled()
            expect(info).to_have_text('')
            expect(edge).to_be_hidden()
            upload.set_input_files(partial)
            page.evaluate('() => window.finish()')
            expect(info).to_contain_text('Unknown gap')
            frame['aperture']['stale'] = True
            emit('snapshot')
            expect(upload).to_be_disabled()
            expect(info).to_have_text('')
            expect(edge).to_be_hidden()
            assert not errors, errors
            print('Traversal smoke passed in', browser.browser_type.name, browser.version)
            browser.close()
    finally:
        server.terminate()
        server.wait()


if __name__ == '__main__':
    smoke()
