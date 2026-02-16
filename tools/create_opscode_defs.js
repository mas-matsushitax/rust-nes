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

  // --- データの準備：セパレータ以降を結合して扱いやすくする ---
  const sepIdx = l.findIndex(v => v.includes("=3D=3D=3D=3D=3D"))
  if (sepIdx === -1) return

  // 空行を除外して一行に結合（行を跨ぐ Status flags: に対応するため）
  const rawContent = l.slice(sepIdx + 1)
    .map(v => v.trim())
    .filter(v => v !== "")
    .join(" ")

  let description = ""
  let affectedFlags = {}

  // --- description と affectedFlags の抽出 ---
  if (rawContent.includes("Status flags:")) {
    const parts = rawContent.split("Status flags:")
    // 前半が説明
    description = parts[0].trim().replace(/\. /g, ".\n").replace(/\n=$/, "")
    
    // 後半からフラグを抽出（次のセクションやテーブル開始記号の手前まで）
    const flagsPart = parts[1].split("Addressing")[0].split("---")[0].trim()
    
    if (flagsPart !== "-" && flagsPart !== "") {
      // "N,Z,C" などを分割してオブジェクト化
      flagsPart.split(",").forEach(f => {
        const flag = f.trim()
        if (flag) {
          affectedFlags[flag] = "Undocumented"
        }
      })
    }
  } else {
    // Status flagsがない場合はテーブル開始点までをdescriptionとする
    const tableMarker = "------------"
    const tableStartIdx = rawContent.indexOf(tableMarker)
    description = tableStartIdx !== -1 
      ? rawContent.substring(0, tableStartIdx).trim().replace(/\. /g, ".\n")
      : rawContent.trim()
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
      title: name,
      description,
      affectedFlags, // 解析したフラグを格納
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
    
    const descriptions = []
    let affectedFlags = {}
    let nextEl = h3.nextElementSibling

    // 1. description の収集
    while (nextEl && nextEl.tagName !== "H3") {
      const text = nextEl.textContent.trim()
      const hasTable = nextEl.querySelector("table")

      // 中断条件: "Processor Status after use:" というテキスト、もしくは table を含む p タグが来たら収集停止
      if (nextEl.tagName === "P" && (text === "Processor Status after use:" || hasTable)) {
        break
      }

      if (nextEl.tagName === "P") {
        const cleanText = text.replace(/\r?\n/g, " ").replace(/\. /g, ".\n")
        descriptions.push(cleanText)
      }
      
      nextEl = nextEl.nextElementSibling
    }

    // 2. affectedFlags の収集 (h3の下にある最初のtableを探す)
    // nextEl は上記ループで停止した位置から再開、または改めて走査
    let tableSearchEl = h3.nextElementSibling
    while (tableSearchEl && tableSearchEl.tagName !== "H3") {
      const table = tableSearchEl.querySelector("table")
      if (table) {
        const rows = Array.from(table.querySelectorAll("tr"))
        rows.forEach(row => {
          const cols = row.querySelectorAll("td")
          if (cols.length >= 3) {
            const flagKey = cols[0].textContent.trim() // C, Z, N など
            const statusText = cols[2].textContent.trim()            // 説明文
            
            if (statusText !== "Not affected") {
              affectedFlags[flagKey] = statusText
            }
          }
        })
        break // 最初のテーブルを見つけたら終了
      }
      tableSearchEl = tableSearchEl.nextElementSibling
    }

    return {
      name: anchor ? anchor.getAttribute("name") : null,
      title: h3.textContent.trim(),
      description: descriptions.join("\n").replace(/\n=$/, ""),
      affectedFlags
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
      return {name: info.name, title: info.title, description: info.description, affectedFlags: info.affectedFlags, undocumented: false, 
        opcode: `0x${v.opcode}`, bytes: parseInt(v.bytes), cycles: parseInt(v.cycles), cycleCalcMode, addressingMode: v.mode}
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
