import jsdom from "jsdom"
import * as path from "node:path"
import * as url from "node:url"
import { readFile, writeFile } from 'node:fs/promises'

const zip = (a, b, c) => {
  const res = []
  for (let i = 0; i < a.length; i++) {
    res.push([a[i], b[i], c[i]])
  }
  return res
}

const parseUndocumentedOps = async () => {
  const text = await readFile("./refs/undocumented_opcodes.txt", "utf-8")
  const lines = [...text.split("\n"), ""]
  const keyMap = {
    "Implied": "Implied",
    "Immediate": "Immediate",
    "Zero Page": "ZeroPage",
    "Zero Page,X": "ZeroPage_X",
    "Zero Page,Y": "ZeroPage_Y",
    "Absolute": "Absolute",
    "Absolute,X": "Absolute_X",
    "Absolute,Y": "Absolute_Y",
    "(Indirect,X)": "Indirect_X",
    "(Indirect),Y": "Indirect_Y",
  }
  const defs = []
  let found = false
  let l = []
  let op = ""
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] === "=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D") {
      if (found && op) {
        const m = op.match(/\((.+)\)/)
        const name = m[1];

        const s = l.findIndex((v) => v.startsWith("------------"))
        l = l.slice(s + 1)
        const e = l.findIndex((v) => v === "")
        l = l.slice(0, e)
        defs.push([name, l])
      }
      op = lines[i - 1]
      l = [];
      found = true;
    }
    if (found) {
      l.push(lines[i])
    }
  }

  const m = op.match(/\((.+)\)/)
  const name = m[1];

  const s = l.findIndex((v) => v.startsWith("------------"))
  l = l.slice(s + 1)
  const e = l.findIndex((v) => v === "")
  l = l.slice(0, e)
  defs.push([name, l])

  return defs.map(([name, lines]) => {
    return lines.map((v) => {
      const s = v.split("|").map((v) => v.trim())
      const mode = keyMap[s[0]]
      const code = s[2].replace("$", "")
      const bytes = s[3]
      let cycleCalcMode = "None"
      if (s[4].match(/\*/)) {
        cycleCalcMode = "Page"
      }
      const cycles = s[4].replace(/ |\*/g, "").replace("-", "0")
      return {name, title: "", description: "", 
        undocumented: true, opcode: `0x${code}`, bytes: parseInt(bytes), cycles: parseInt(cycles), cycleCalcMode, addressingMode: mode}
    })
  }).flat()
}

const getOpsInfo = (dom) => {
  return Array.from(dom.window.document.querySelectorAll("h3")).map((h3) => {
    const anchor = h3.querySelector("a")
    
    // descriptionの収集
    const descriptions = []
    let nextEl = h3.nextElementSibling

    while (nextEl && nextEl.tagName !== "H3") {
      const text = nextEl.textContent.trim()
      
      // 中断条件: "Processor Status after use:" を含むか、内部に table タグを持つ p タグが来たら終了
      if (nextEl.tagName === "P" && (text.includes("Processor Status after use:") || nextEl.querySelector("table"))) {
        break
      }

      // pタグであれば配列に追加
      if (nextEl.tagName === "P") {
        // 改行コードを半角空白に置換
        const cleanText = text.replace(/\r?\n/g, " ")
        descriptions.push(cleanText)
      }
      
      nextEl = nextEl.nextElementSibling
    }

    return {
      name: anchor.getAttribute("name"),
      title: h3.textContent.trim(),
      description: descriptions.join("\n") // 改行コードで連結
    }
  })
}

const parseDocumentedOps = async () => {
  const text = await readFile("./refs/reference.html", "utf-8")
  const dom = new jsdom.JSDOM(text)

  const opsInfo = getOpsInfo(dom)

  const tables = Array.from(dom.window.document.querySelectorAll("table")).splice(1)
  const psTables = tables.filter((_, i) => i % 2 == 0)
  const amTables = tables.filter((_, i) => i % 2 == 1)

  const psEffects = psTables.map((t) => {
    return Array.from(t.querySelectorAll("tr")).reduce((p, tr) => {
      const items = tr.querySelectorAll("td")
      const flag = items[0].children[0].innerHTML.trim()
      const effect = items[2].innerHTML.trim()
      p[flag] = effect
      return p
    }, {})
  })

  // console.log(psEffects)

  const amVariations = amTables.map((t) => {
    return Array.from(t.querySelectorAll("tr")).splice(1).reduce((p, tr) => {
      const tds = tr.querySelectorAll("td")
      const mode = tds[0].children[0].innerHTML.trim().split("\n").map((l) => l.trim()).join(" ").replace(/\(/g, "").replace(/\)/g, "").replace(/ /g, "").replace(/,/g, "_")
      const opcode = tds[1].textContent.trim().replace("$", "")
      const bytes = tds[2].textContent.trim()
      const cyclesRaw = tds[3].textContent.trim()
      const cycles = cyclesRaw.split(" ")[0]
      const cyclesComment = cyclesRaw.split(" ").splice(1).join(" ").split("\n").map((l) => l.trim()).join(" ")
      p.push({ mode, opcode, bytes, cycles, cyclesComment })
      return p
    }, [])
  })

  // console.log(amVariations)

  return zip(opsInfo, psEffects, amVariations).map(([info, effects, variations]) => {
    return variations.map((v) => {
      let cycleCalcMode = "None"
      if (v.cyclesComment == "(+1 if page crossed)") {
        cycleCalcMode = "Page"
      } else if (v.cyclesComment) {
        cycleCalcMode = "Branch"
      }
      return {name: info.name, title: info.title, description: info.description, 
        undocumented: false, opcode: `0x${v.opcode}`, bytes: parseInt(v.bytes), cycles: parseInt(v.cycles), cycleCalcMode, addressingMode: v.mode}
    })
  }).flat()
}

const main = async () => {
  const defs = await parseDocumentedOps()
  // console.log(defs)

  const undocDefs = await parseUndocumentedOps();
  // console.log(undocDefs)

  const mergedDefs = [...defs, ...undocDefs];

  // nameでソート
  // mergedDefs.sort((a, b) => {
  //   if (a.name < b.name) return -1;
  //   if (a.name > b.name) return 1;
  //   return 0;
  // });

  const __dirname = url.fileURLToPath(new URL('.', import.meta.url));
  const filePath = path.join(__dirname, "defs", "opscode_defs.json")
  const jsonString = JSON.stringify(mergedDefs, null, 2)
  await writeFile(filePath, jsonString, "utf-8")

  console.log("done.")
}

await main()
