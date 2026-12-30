"""Optional end-to-end smoke test against a local running release."""
from playwright.sync_api import sync_playwright
import os
from pathlib import Path
BASE = 'http://127.0.0.1:4180'
screens = Path('.local')
screens.mkdir(exist_ok=True)
with sync_playwright() as pw:
    browser=pw.chromium.launch(channel=os.getenv('BROWSER_CHANNEL','chrome'))
    page=browser.new_page(viewport={'width':1400,'height':990})
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on("console",lambda m:print(m.type,m.text[:130]) if m.type in ['error','warning'] else None)
    page.set_default_timeout(9500)
    page.goto(BASE)
    page.wait_for_selector('.cta')
    page.evaluate('document.fonts.ready')
    page.screenshot(path=screens/'home.jpg',full_page=True)
    page.get_by_role('button',name='Change zone:',exact=False).click()
    assert page.locator('dialog button').count()==29
    page.locator('dialog button.active').click()
    page.get_by_role('button',name='Run simulation').click()
    page.wait_for_selector('canvas',timeout=35000)
    page.wait_for_timeout(1600)
    page.screenshot(path=screens/'report.jpg')
    print(page.locator('.rankList>button').count(),page.locator('.kpis').inner_text())
    page.locator('.rankList>button').nth(1).click()
    page.wait_for_selector('canvas')
    page.locator('[aria-label="Validation trial"]').select_option('slow')
    page.wait_for_selector('canvas')
    page.locator('[aria-label="Pause"]').click()
    page.get_by_text('+1f',exact=True).click()
    page.locator('.playlist').click()
    page.wait_for_selector('canvas')
    page.locator('[aria-label="Replay speed"]').select_option('4')
    page.get_by_role('heading', name='Rotation 02').wait_for(timeout=14000)
    page.locator('.playlist').click()
    page.reload()
    page.wait_for_selector('canvas')
    page.set_viewport_size({'width':390,'height':844})
    page.wait_for_timeout(200)
    page.screenshot(path=screens/'phone-results.jpg',full_page=True)
    assert page.evaluate('document.documentElement.scrollWidth <= innerWidth')
    page.get_by_text('Simulation',exact=True).click()
    page.screenshot(path=screens/'phone.jpg',full_page=True)
    assert page.evaluate('document.documentElement.scrollWidth <= innerWidth')
    print('Page errors:',errors)
    assert not errors
    browser.close()
