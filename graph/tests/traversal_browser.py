"""Optional smoke test: run from graph/ after npm run build with Playwright Firefox."""
import os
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
            assert not errors, errors
            print('Traversal smoke passed in', browser.browser_type.name, browser.version)
            browser.close()
    finally:
        server.terminate()
        server.wait()


if __name__ == '__main__':
    smoke()
