import { readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
import url from 'node:url'

const __dirname = url.fileURLToPath(new URL('.', import.meta.url))
const inputPath = path.join(__dirname, "defs", "opscode_defs.json")

const generateCpuCall = async () => {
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
            _ => todo!(),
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

await generateCpuCall()
