import { readFile, writeFile, rename, unlink, access } from 'node:fs/promises'
import path from 'node:path'
import url from 'node:url'

const generateCpuCall = async () => {
  const __dirname = url.fileURLToPath(new URL('.', import.meta.url))
  const inputPath = path.join(__dirname, "..", "refdocs", "opscode_defs.json")
  const outputPath = path.join(__dirname, "..", "nesemu", "src", "cpu", "cpu_call.rs")
  try {
    const rawData = await readFile(inputPath, "utf-8")
    const defs = JSON.parse(rawData)

    let matchArms = ""
    let lastOpName = ""

    defs.forEach((op) => {
      // 命令名が変わるタイミングでコメントを挿入
      if (op.name !== lastOpName) {
        matchArms += `            // ${op.name}\n`
        lastOpName = op.name
      }

      const pcIncr = op.bytes - 1
      const methodName = op.name.toLowerCase()
      const mode = `&AddressingMode::${op.addressingMode}`

      if (pcIncr === 0) {
        // bytes が 1 の場合：PC加算なしの1行形式
        matchArms += `            ${op.opcode} => self.${methodName}(${mode}),\n`
      } else {
        // bytes が 2以上 の場合：ブロック形式
        matchArms += `            ${op.opcode} => {\n`
        matchArms += `                self.${methodName}(${mode});\n`
        matchArms += `                self.program_counter += ${pcIncr};\n`
        matchArms += `            }\n`
      }
    })

    const template = `use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
    pub fn call(&mut self, opcode: u8) {
        match opcode {
${matchArms}
        }
    }
}
`

    await writeFile(outputPath, template, "utf-8")
    console.log(`Successfully generated: ${outputPath}`)
  } catch (error) {
    console.error("Error generating Rust file:", error)
  }
}

const flagNames = {
  "C": "Carry Flag",
  "Z": "Zero Flag",
  "I": "Interrupt Disable",
  "D": "Decimal Mode Flag",
  "B": "Break Command",
  "V": "Overflow Flag",
  "N": "Negative Flag"
}

const _mergeCpuOpcodeBodies = (newContent, backupContent) => {
  const isTodoBody = (bodyText) => {
    const trimmed = bodyText.trim()
    return /^todo!\(\s*(?:"[^"]*")?\s*\);\s*$/.test(trimmed)
  }

  const extractBodies = (content) => {
    const lines = content.split(/\r?\n/)
    const bodies = new Map()

    let inFunc = false
    let currentName = ""
    let braceCount = 0
    let bodyLines = []

    const countBraces = (line) => {
      let count = 0
      for (const ch of line) {
        if (ch === "{") count += 1
        if (ch === "}") count -= 1
      }
      return count
    }

    for (const line of lines) {
      if (!inFunc) {
        const match = line.match(/^\s*pub fn\s+([a-zA-Z0-9_]+)\s*\(/)
        if (match) {
          inFunc = true
          currentName = match[1]
          braceCount = countBraces(line)
          bodyLines = []
        }
        continue
      }

      braceCount += countBraces(line)
      if (braceCount === 0) {
        const bodyText = bodyLines.join("\n")
        if (!isTodoBody(bodyText)) {
          bodies.set(currentName, bodyText)
        }
        inFunc = false
        currentName = ""
        bodyLines = []
        continue
      }

      bodyLines.push(line)
    }

    return bodies
  }

  const replaceBodies = (content, bodies) => {
    const lines = content.split(/\r?\n/)
    const output = []

    let inFunc = false
    let currentName = ""
    let braceCount = 0
    let bodyLines = []

    const countBraces = (line) => {
      let count = 0
      for (const ch of line) {
        if (ch === "{") count += 1
        if (ch === "}") count -= 1
      }
      return count
    }

    const pushBody = (bodyText) => {
      if (bodyText.length === 0) return
      const bodyLines = bodyText.split(/\r?\n/)
      output.push(...bodyLines)
    }

    for (const line of lines) {
      if (!inFunc) {
        const match = line.match(/^\s*pub fn\s+([a-zA-Z0-9_]+)\s*\(/)
        if (match) {
          inFunc = true
          currentName = match[1]
          braceCount = countBraces(line)
          bodyLines = []
          output.push(line)
          continue
        }
        output.push(line)
        continue
      }

      braceCount += countBraces(line)
      if (braceCount === 0) {
        if (bodies.has(currentName)) {
          pushBody(bodies.get(currentName))
        } else {
          output.push(...bodyLines)
        }
        output.push(line)
        inFunc = false
        currentName = ""
        bodyLines = []
        continue
      }

      bodyLines.push(line)
    }

    return output.join("\n")
  }

  const bodies = extractBodies(backupContent)
  return replaceBodies(newContent, bodies)
}

const generateCpuOpcodes = async () => {
  const __dirname = url.fileURLToPath(new URL('.', import.meta.url))
  const inputPath = path.join(__dirname, "..", "refdocs", "opscode_defs.json")
  const outputPath = path.join(__dirname, "..", "nesemu", "src", "cpu", "cpu_opcodes.rs")
  const backupPath = path.join(__dirname, "..", "nesemu", "src", "cpu", "cpu_opcodes_bak.rs")

  try {
    const rawData = await readFile(inputPath, "utf-8")
    const defs = JSON.parse(rawData)

    let hasBackup = false
    try {
      await access(outputPath)
      try {
        await unlink(backupPath)
      } catch (error) {
        if (error.code !== "ENOENT") throw error
      }
      await rename(outputPath, backupPath)
      hasBackup = true
    } catch (error) {
      if (error.code !== "ENOENT") throw error
    }

    // 1. 命令名（name）でグループ化
    const groupedOps = defs.reduce((acc, op) => {
      if (!acc[op.name]) acc[op.name] = []
      acc[op.name].push(op)
      return acc
    }, {})

    let functionsCode = ""

    for (const [name, variants] of Object.entries(groupedOps)) {
      const first = variants[0]
      const methodName = name.toLowerCase()

      // --- Affected Flags セクション ---
      let affectedFlagsDoc = ""
      if (first.affectedFlags && Object.keys(first.affectedFlags).length > 0) {
        affectedFlagsDoc = "    ///\n    /// ## Affected Flags\n"
        for (const [key, desc] of Object.entries(first.affectedFlags)) {
          const fullName = flagNames[key.toUpperCase()] || key
          affectedFlagsDoc += `    /// - **${fullName}**: ${desc}\n`
        }
      }

      // --- Instruction Information テーブル (Undocumentedを削除) ---
      let tableDoc = "    ///\n    /// ## Instruction Information\n"
      tableDoc += "    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |\n"
      tableDoc += "    /// | --- | --- | --- | --- | --- |\n"
      
      variants.forEach(v => {
        tableDoc += `    /// | ${v.opcode} | ${v.bytes} | ${v.cycles} | ${v.addressingMode} | ${v.cycleCalcMode} |\n`
      })

      // --- 関数ブロックの生成 ---
      functionsCode += `    /// # ${first.title}\n`
      functionsCode += `    ///\n`
      // 英文説明
      const descriptionDocEn = first.description
        .split('\n')
        .map(line => `    /// ${line}`)
        .join('\n')
      functionsCode += `${descriptionDocEn}\n`

      // 和文説明（description_ja）
      if (first.description_ja && first.description_ja.trim().length > 0) {
        const descriptionDocJa = first.description_ja
          .split('\n')
          .map(line => `    /// ${line}`)
          .join('\n')
        functionsCode += `    ///\n`
        functionsCode += `    /// [JA]\n`
        functionsCode += `${descriptionDocJa}\n`
      }

      functionsCode += affectedFlagsDoc
      functionsCode += tableDoc
      functionsCode += `    pub fn ${methodName}(&mut self, mode: &AddressingMode) {\n`
      functionsCode += `        todo!("${methodName}");\n`
      functionsCode += `    }\n\n`
    }

    const template = `#![allow(unused_variables)]

use crate::enums::{AddressingMode, CpuFlag};
use crate::traits::Mem;

use super::CPU;

impl CPU {
${functionsCode.trimEnd()}
}
`

    await writeFile(outputPath, template, "utf-8")

    if (hasBackup) {
      try {
        const [newContent, backupContent] = await Promise.all([
          readFile(outputPath, "utf-8"),
          readFile(backupPath, "utf-8")
        ])
        const merged = _mergeCpuOpcodeBodies(newContent, backupContent)
        if (merged !== newContent) {
          await writeFile(outputPath, merged, "utf-8")
        }
        await unlink(backupPath)
      } catch (error) {
        console.error("Error merging opcode bodies:", error)
      }
    }

    console.log(`Successfully generated: ${outputPath}`)
  } catch (error) {
    console.error("Error generating Rust file:", error)
  }
}
await generateCpuCall()
await generateCpuOpcodes()
