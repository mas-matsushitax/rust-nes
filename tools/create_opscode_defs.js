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
  let currentLines = []
  let opNameLine = ""

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim()

    if (line === "=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D=3D") {
      // 次のセクション開始時に前のセクションを確定
      if (opNameLine && currentLines.length > 0) {
        processSection(opNameLine, currentLines, defs, keyMap)
      }
      opNameLine = lines[i - 1] // セパレータの1行上が名前
      currentLines = []
    }
    currentLines.push(lines[i])
  }

  // 最後のセクションを処理
  if (opNameLine && currentLines.length > 0) {
    processSection(opNameLine, currentLines, defs, keyMap)
  }

  return defs.flat()
}

// セクションごとの解析処理
const processSection = (opLine, l, defs, keyMap) => {
  const m = opLine.match(/\((.+)\)/)
  if (!m) return
  const name = m[1]

  // --- descriptionの抽出 ---
  const sepIdx = l.findIndex(v => v.includes("=3D=3D=3D=3D=3D"))
  let description = ""
  
  if (sepIdx !== -1) {
    // セパレータ（===）より後の行を取得し、空行を除外して一旦結合
    const rawContent = l.slice(sepIdx + 1)
      .map(v => v.trim())
      .filter(v => v !== "")
      .join(" ")

    // "Status flags:" が現れる直前までを抽出
    if (rawContent.includes("Status flags:")) {
      description = rawContent.split("Status flags:")[0].trim().replace(/\. /g, ".\n").replace(/\n=$/, "")
    } else {
      // Status flagsが見つからない場合はテーブル開始点（---）までを探す
      const tableMarker = "------------"
      const contentStr = l.slice(sepIdx + 1).join(" ")
      const tableStartIdx = contentStr.indexOf(tableMarker)
      description = tableStartIdx !== -1 
        ? contentStr.substring(0, tableStartIdx).trim() 
        : rawContent.trim()
    }
  }

  // --- 命令テーブルの抽出 ---
  const s = l.findIndex(v => v.startsWith("------------"))
  if (s === -1) return

  const tableLines = l.slice(s + 1)
  const e = tableLines.findIndex(v => v.trim() === "")
  const validTableLines = e === -1 ? tableLines : tableLines.slice(0, e)

  const opcodes = validTableLines.map((v) => {
    const cols = v.split("|").map(c => c.trim())
    if (cols.length < 5) return null

    const mode = keyMap[cols[0]]
    const code = cols[2].replace("$", "")
    const bytes = cols[3]
    let cycleCalcMode = "None"
    if (cols[4].match(/\*/)) {
      cycleCalcMode = "Page"
    }
    const cycles = cols[4].replace(/ |\*/g, "").replace("-", "0")

    return {
      name,
      title: name, // nameとtitleを同一にする
      description, // 抽出した説明文を格納
      undocumented: true,
      opcode: `0x${code}`,
      bytes: parseInt(bytes),
      cycles: parseInt(cycles),
      cycleCalcMode,
      addressingMode: mode
    }
  }).filter(v => v !== null)

  defs.push(opcodes)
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
        const cleanText = text.replace(/\r?\n/g, " ").replace(/\. /g, ".\n")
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
