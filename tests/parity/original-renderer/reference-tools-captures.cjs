const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const content = ".host-edit.tools"
  const title = content + " .nav .left"
  const httpInput = content + " .el-input input"
  const cards = content + " .el-card"
  const scrolling = content + " .el-scrollbar__wrap"
  const searchLabels = () => js(`[...document.querySelectorAll('${cards} .text-lg')].map(n=>n.textContent.trim())`)
  const literal = value => JSON.stringify(value)

  async function open(tool, [width, height, lang, theme], selector, extra = {}) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { tool, width: String(width), lang, theme, folded: width === 800 ? "1" : "0", ...extra },
    })
    await until(`Boolean(document.querySelector(${literal(selector)}))`)
    assert.deepEqual(await js("[innerWidth,innerHeight,document.documentElement.lang,document.documentElement.className]"),
      [width, height, lang, theme])
    assert.equal(await js("document.querySelectorAll('.main-right-panel .el-tree').length"), 1)
  }

  async function shot(name, selectors) {
    await wait(280)
    const geometry = await js(`(() => {
      const measure = selector => {
        const node = document.querySelector(selector)
        if (!node) return null
        const { x, y, width, height } = node.getBoundingClientRect()
        const style = getComputedStyle(node)
        return { x, y, width, height, scrollHeight: node.scrollHeight, scrollTop: node.scrollTop,
          font: style.fontFamily, fontSize: style.fontSize }
      }
      return { size: [innerWidth, innerHeight], backingScale: devicePixelRatio,
        locale: document.documentElement.lang, theme: document.documentElement.className,
        title: document.querySelector(${literal(title)}).textContent.trim(),
        boxes: Object.fromEntries(${literal(["#container > .aside", ".main-right-panel", content, title, ...selectors])}
          .map(selector => [selector, measure(selector)])) }
    })()`)
    for (const selector of selectors) assert.ok(geometry.boxes[selector], selector)
    console.log("REFERENCE_TOOLS " + JSON.stringify({ name, ...geometry }))
    const image = await w.webContents.capturePage()
    fs.writeFileSync(path.join(root, "original-reference-" + name + ".png"), image.toPNG())
  }

  async function input(selector, text) {
    await js(`{const field = document.querySelector(${literal(selector)});
      field.value = ${literal(text)};
      field.dispatchEvent(new InputEvent("input",{bubbles:true,data:${literal(text)}}));
    }`)
  }

  async function clickAt(selector, index = 0) {
    await js(`document.querySelectorAll(${literal(selector)})[${index}].click()`)
  }

  async function selectMime(index, query, option, scroll = false) {
    const controls = content + " .el-select"
    if (scroll) await js(`document.querySelectorAll(${literal(controls)})[${index}].scrollIntoView({block:'nearest'})`)
    await clickAt(controls + " .el-select__wrapper", index)
    await js(`{const field=document.querySelectorAll(${literal(controls + " input")})[${index}];
      field.value=${literal(query)};
      field.dispatchEvent(new InputEvent("input",{bubbles:true,data:${literal(query)}}));}`)
    await until(`[...document.querySelectorAll(".el-select-dropdown__item")].some(node =>
      node.getBoundingClientRect().height && node.textContent.trim() === ${literal(option)})`)
    await js(`[...document.querySelectorAll(".el-select-dropdown__item")].find(node =>
      node.getBoundingClientRect().height && node.textContent.trim() === ${literal(option)}).click()`)
    await until(`![...document.querySelectorAll(".el-select-dropdown__item")].some(node =>
      node.getBoundingClientRect().height && node.textContent.trim() === ${literal(option)})`)
  }

  for (const display of [[1200, 800, "en", "light"], [800, 600, "zh", "dark"]]) {
    const tag = [display[0], display[2], display[3]].join("-")

    await open("http-status-codes", display, httpInput)
    await until(`document.querySelectorAll(${literal(cards)}).length === 63`)
    await shot("http-" + tag + "-all", [httpInput, cards, content + " .el-scrollbar__wrap"])
    await input(httpInput, "WebDav")
    await until(`document.querySelectorAll(${literal(cards)}).length === 3`)
    assert.deepEqual(await searchLabels(), ["102 Processing", "207 Multi-Status", "208 Already Reported"])
    assert.ok(await js(`[...document.querySelectorAll(${literal(cards)})].every(n=>n.innerText.includes("For WebDav."))`))
    await shot("http-" + tag + "-webdav", [httpInput, cards])
    await input(httpInput, "no-status-fixture")
    await until(`document.querySelectorAll(${literal(cards)}).length === 0`)
    assert.ok(await js(`document.querySelector(${literal(content)}).innerText.includes("Search results")`))
    await input(httpInput, "   ")
    await until(`document.querySelectorAll(${literal(cards)}).length === 63`)

    await open("mime-types", display, content + " .el-select")
    await until(`document.querySelectorAll(${literal(content + " .el-table__row")}).length === 1015`)
    assert.deepEqual(await js("[window.referenceTools.mimeRequests,window.referenceTools.mimeLoads]"), [1, 1])
    await shot("mime-" + tag + "-initial", [content + " .el-select", content + " .el-table", cards])
    await selectMime(0, "image/jpeg", "image/jpeg")
    await selectMime(1, ".jpg", ".jpg", true)
    await until(`[...document.querySelectorAll(${literal(cards)})][1].innerText.includes("image/jpeg")`)
    assert.deepEqual(await js(`[...document.querySelector(${literal(cards)}).querySelectorAll(".el-tag")].map(n => n.textContent.trim())`),
      ["image/jpeg", ".jpg", ".jpeg", ".jpe"])
    await js(`document.querySelector(${literal(scrolling)}).scrollTop = ${display[0] === 800 ? 48 : 0}`)
    await shot("mime-" + tag + "-jpeg", [content + " .el-select", content + " .el-table", cards, scrolling])

    await open("git-cheatsheet", display, content + " .code-line.command")
    await until(`document.querySelectorAll(${literal(content + " .copy-btn-placeholder button")}).length === 90`)
    assert.deepEqual(await js(`[...document.querySelectorAll("${content} article h2")].slice(0,2).map(n=>n.innerText)`),
      ["Configuration", "Get started"])
    assert.equal(await js(`document.querySelectorAll("${content} .code-line.comment button").length`), 0)
    assert.equal(await js(`document.querySelectorAll("${content} .line-content span[style]").length > 0`), true)
    await shot("git-" + tag + "-initial", [content + " article", content + " .code-block-wrapper", content + " .copy-btn-placeholder button"])
    const copyButton = content + " .copy-btn-placeholder button"
    const branch = content + " article > ul:first-of-type"
    const branchGeometry = await js(`(() => {
      const list = document.querySelector(${literal(branch)})
      const article = list.closest("article")
      const range = document.createRange()
      range.selectNodeContents(list.children[0].firstElementChild)
      const line = range.getBoundingClientRect()
      const first = list.children[0].querySelector(".code-block-wrapper").getBoundingClientRect()
      const second = list.children[1].getBoundingClientRect()
      return {
        marker: getComputedStyle(list.children[0]).listStyleType,
        indent: first.x - article.getBoundingClientRect().x,
        titleToCode: first.y - list.children[0].getBoundingClientRect().y,
        codeToNext: second.y - first.bottom,
        firstLineX: line.x - article.getBoundingClientRect().x
      }
    })()`)
    assert.deepEqual(branchGeometry, { marker: "none", indent: 32, titleToCode: 28, codeToNext: 24, firstLineX: 32 })
    await js(`{
      const list = document.querySelector(${literal(branch)})
      const scroller = list.closest(".el-scrollbar__wrap")
      const heading = [...list.closest("article").querySelectorAll("h2")].find(n => n.textContent === "Branching")
      scroller.scrollTop = heading.getBoundingClientRect().y - scroller.getBoundingClientRect().y - 24
    }`)
    await shot("git-" + tag + "-branching", [branch, branch + " > li", branch + " .code-block-wrapper"])
    await js(`document.querySelector(${literal(scrolling)}).scrollTop = 0`)
    const copyIcon = () => js(`document.querySelector(${literal(copyButton + " svg path")}).getAttribute("d")`)
    const originalIcon = await copyIcon()
    await clickAt(copyButton)
    assert.deepEqual(await js("window.referenceTools.clipboard"), ['git config --global user.name "[name]"'])
    assert.notEqual(await copyIcon(), originalIcon)
    await shot("git-" + tag + "-copied", [content + " .code-block-wrapper", copyButton, ".el-message"])
    await until(`document.querySelector(${literal(copyButton + " svg path")}).getAttribute("d") === ${literal(originalIcon)}`)

    await open("regex-cheatsheet", display, content + " article table")
    assert.equal(await js(`document.querySelectorAll("${content} article table").length`), 9)
    assert.equal(await js(`getComputedStyle(document.querySelector("${content} article")).userSelect`), "text")
    await shot("regex-" + tag + "-initial", [content + " article", content + " article table"])
    const links = content + " article a"
    await js(`Array.from(document.querySelectorAll(${literal(links)})).at(-1).scrollIntoView({block:'end'})`)
    await until(`document.querySelector(${literal(content + " .el-scrollbar__wrap")}).scrollTop > 0`)
    await shot("regex-" + tag + "-references", [content + " .el-scrollbar__wrap", links])
    const urls = await js(`[...document.querySelectorAll(${literal(links)})].map(n=>n.getAttribute("href"))`)
    assert.deepEqual(urls, [
      "https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_Expressions",
      "https://leaverou.github.io/regexplained/",
    ])
    await clickAt(links)
    await clickAt(links, 1)
    assert.deepEqual(await js("window.referenceTools.links"), urls)
  }

  await open("git-cheatsheet", [1200, 800, "vi", "light"], content + " .code-line.command")
  await until(`document.querySelectorAll("${content} .copy-btn-placeholder button").length === 90`)
  assert.equal(await js(`document.querySelector("${content} article h2").innerText`), "Cấu hình")
  await shot("git-1200-vi-light-initial", [content + " article", content + " .code-block-wrapper"])
  await clickAt(content + " .copy-btn-placeholder button")
  assert.deepEqual(await js("window.referenceTools.clipboard"), ['git config --global user.name "[tên]"'])

  await open("mime-types", [1200, 800, "en", "light"], content + " .el-select", { mimeFailure: "1" })
  await until("window.referenceTools.mimeRequests === 1")
  assert.equal(await js(`document.querySelectorAll("${content} .el-table__row").length`), 0)
  assert.equal(await js("window.referenceTools.mimeLoads"), 0)
  await shot("mime-1200-en-light-empty-data", [content + " .el-select", content + " .el-table"])

  await open("mime-types", [1200, 800, "en", "light"], content + " .el-select")
  await until(`document.querySelectorAll(${literal(content + " .el-table__row")}).length === 1015`)
  await js("window.referenceToolsStore.id = 'http-status-codes'")
  await until(`!!document.querySelector(${literal(httpInput)})`)
  await js("window.referenceToolsStore.id = 'mime-types'")
  await until(`document.querySelectorAll(${literal(content + " .el-table__row")}).length === 1015`)
  assert.deepEqual(await js("[window.referenceTools.mimeRequests,window.referenceTools.mimeLoads]"), [2, 1])

  console.log("Reference Tools original Vue search, MIME lookups, Git copy and Regex links passed.")
}
