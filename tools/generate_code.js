import { readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
import url from 'node:url'

const generateCpuCall = async () => {
  const __dirname = url.fileURLToPath(new URL('.', import.meta.url))
  const inputPath = path.join(__dirname, "defs", "opscode_defs.json")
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

const generateCpuOpcodes = async () => {
  const __dirname = url.fileURLToPath(new URL('.', import.meta.url))
  const inputPath = path.join(__dirname, "defs", "opscode_defs.json")
  const outputPath = path.join(__dirname, "..", "nesemu", "src", "cpu", "cpu_opcodes.rs")

  try {
    const rawData = await readFile(inputPath, "utf-8")
    const defs = JSON.parse(rawData)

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
      // 説明文内の改行にも /// を付与
      const descriptionDoc = first.description.split('\n').map(line => `    /// ${line}`).join('\n')
      
      functionsCode += `${descriptionDoc}\n`
      functionsCode += affectedFlagsDoc
      functionsCode += tableDoc
      functionsCode += `    pub fn ${methodName}(&mut self, mode: &AddressingMode) {\n`
      functionsCode += `        todo!();\n`
      functionsCode += `    }\n\n`
    }

    const template = `#![allow(unused_variables)]

use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
${functionsCode.trimEnd()}
}
`

    await writeFile(outputPath, template, "utf-8")
    console.log(`Successfully generated: ${outputPath}`)
  } catch (error) {
    console.error("Error generating Rust file:", error)
  }
}
await generateCpuCall()
await generateCpuOpcodes()
