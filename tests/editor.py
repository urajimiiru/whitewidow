"""Run with Python Playwright and its WebKit browser. No real device or profile files."""
from pathlib import Path
from playwright.sync_api import sync_playwright

UI = Path(__file__).resolve().parents[1] / "ui"
HTML = ((UI / "index.html").read_text()
        .replace("/*STYLES*/", (UI / "style.css").read_text())
        .replace("/*CONTROLS*/", (UI / "controls.js").read_text())
        .replace("/*EDITOR*/", (UI / "editor.js").read_text()))

# Exercise the exact embedded document with a deterministic native transport.
BRIDGE = """
window.log = [];
window.saved = Object.create(null);
window.maps = [];
window.devices = [{link:"usb", location:123}];
window.confirmed = true;
window.webkit = {messageHandlers: {widow: {postMessage(raw) {
    const m=JSON.parse(raw);
    window.log.push(m);
    let data={};
    if(m.op==="bindings") data=window.maps;
    if(m.op==="savebindings") window.maps=m.rules;
    if(m.op==="scan") data={links:devices,collections:[],notes:[]};
    if(m.op==="save") window.saved[m.name]=m.scene;
    if(m.op==="delete") delete window.saved[m.name];
    if(["save","delete","profiles"].includes(m.op)) data=window.saved;
    if(m.op==="apply") data={confirmed:window.confirmed};
    queueMicrotask(()=>window.receive({id:m.id,data}));
}}}};
"""


def run(page):
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.evaluate(BRIDGE)
    page.set_content(HTML)
    page.wait_for_function("document.querySelector('#apply').disabled === false")
    js = page.evaluate

    def click(selector):
        js("(s)=>document.querySelector(s).click()", selector)

    def mode(name):
        click(f"[data-mode={name}]")

    def paint(index, event="pointerdown"):
        js("""([i,event])=>document.querySelector('[data-index="'+i+'"]').dispatchEvent(
             new PointerEvent(event,{bubbles:true,button:0,buttons:1}))""", [index, event])

    assert js("document.querySelectorAll('.key').length") == 109
    assert js("new Set([...document.querySelectorAll('.key')].map(e=>e.dataset.index)).size") == 109
    click("[data-iso=true]")
    assert js("document.querySelectorAll('.key').length") == 110
    for width, height in [(1030,756),(820,610),(1280,800)]:
        page.set_viewport_size({"width":width,"height":height})
        for effect in ["static","breathe","reactive","starlight","spectrum","off","wave","gradient","paint"]:
            mode(effect)
            assert js("document.body.scrollWidth <= innerWidth"), (effect, width)
            assert js("document.body.scrollHeight <= innerHeight+2"), (effect, height)
            assert js("document.querySelector('#brightness').disabled") == (effect == "off")
    assert not js("window.log.some(m=>m.op==='apply')")
    js("""()=>{const el=document.querySelector('[aria-label="Primary color hex"]');
               el.value='#A1B2C3';el.dispatchEvent(new Event('input'))}""")
    paint(46)
    paint(47, "pointerover")
    js("window.dispatchEvent(new PointerEvent('pointerup'))")
    click("#undo")
    js("window.dispatchEvent(new PointerEvent('pointerup'))")
    click("#apply")
    assert js("window.log.at(-1).scene.pixels[46]") != [161,178,195]
    paint(46)
    js("window.dispatchEvent(new PointerEvent('pointerup'))")
    click("#save")
    js("""()=>{const el=document.querySelector('#content input');
        el.value='Evening <kbd>';el.dispatchEvent(new Event('input'))}""")
    click("#content .primary")
    mode("off")
    click("#profiles")
    assert js("document.querySelectorAll('kbd').length") == 0
    click("#content .row button")
    click("#apply")
    last = js("window.log.at(-1)")
    assert last["location"] == 123 and last["link"] == "usb"
    assert last["scene"]["effect"] == "paint" and last["scene"]["iso"]
    assert last["scene"]["pixels"][46] == [161,178,195]
    assert js("document.querySelector('#status').className") == "ok"
    # Firmware presets change the preview only. No recurring device writes.
    before = js("window.log.length")
    for idx in range(10):
        click("#presets")
        click(f".presetGrid button:nth-child({idx+1})")
        assert js("document.querySelector('[data-mode][aria-pressed=true]').dataset.mode") in [
            "wave","reactive","breathe","starlight","spectrum","static"]
    assert js("window.log.length") == before
    click("#shortcuts")
    click("#content .row button")
    assert js("window.maps[0].trigger.code") == 263
    assert js("window.maps[0].action.chord.mods") == 8
    for label, value in [("Trigger key","256"), ("Action","profile")]:
        js("""([label,value])=>{const el=document.querySelector('[aria-label="'+label+'"]');
            el.value=value;el.dispatchEvent(new Event('change'))}""",[label,value])
    click("#content .row button")
    assert js("window.maps[1].action.name") == "Evening <kbd>"
    click("#content>.primary")
    assert js("window.log.at(-1).op") == "enable"
    assert js("window.log.at(-1).rules.length") == 2
    click("#content>.danger")
    assert js("window.log.at(-1).op") == "disable"
    click("#close")
    click("#profiles")
    click("#content [title^=Delete]")
    click("#content .danger")
    assert js("Object.keys(window.saved).length") == 0
    click("#close")
    js("window.devices.push({link:'receiver',location:456});window.confirmed=false")
    click("#refresh")
    js("""()=>{const link=document.getElementById('link');
        link.value='receiver';link.dispatchEvent(new Event('change'))}""")
    click("#apply")
    assert js("window.log.at(-1).location") == 456
    assert js("document.getElementById('status').className") == "error"
    js("window.devices=[]")
    click("#refresh")
    assert js("document.querySelector('#apply').disabled")
    assert not errors, errors
    print("WebKit passed all modes, responsive layouts, paint/undo, profiles, device selection and reply states.")


if __name__ == "__main__":
    with sync_playwright() as pw:
        browser = pw.webkit.launch(executable_path=pw.webkit.executable_path)
        try:
            run(browser.new_page(viewport={"width":1030,"height":756}))
        finally:
            browser.close()
