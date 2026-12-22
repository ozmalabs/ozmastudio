// Optional layout and offline checks. Supply a validated report produced by endurance_report.py.
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {pathToFileURL} from 'node:url';

const {firefox}=createRequire(import.meta.url)('playwright');
const url=pathToFileURL(process.argv[2]).href;
const browser=await firefox.launch();
try{
  for(const width of [320,390,1440]){
    const page=await browser.newPage({viewport:{width,height:900},offline:true});
    const requests=[];
    page.on('request',r=>requests.push(r.url()));
    await page.goto(url);
    assert.equal(page.url(),url);
    assert.deepEqual(requests.filter(r=>r!==url),[]);
    assert.equal(await page.locator('svg[role="img"]').count(),4);
    assert.equal(await page.locator('script').count(),0);
    for(const summary of await page.locator('summary').all())await summary.click();
    assert.equal(await page.locator('table:visible').count(),4);
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'report overflows at '+width);
    await page.close();
  }
  console.log('Offline report passed at 320, 390 and 1440 px');
}finally{await browser.close();}
