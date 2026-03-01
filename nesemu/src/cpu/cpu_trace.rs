use std::collections::HashMap;
use std::sync::OnceLock;

use crate::enums::AddressingMode;
use crate::traits::Mem;

use super::CPU;

#[derive(serde::Deserialize)]
struct OpCodeDef {
    name: String,
    opcode: String,
    bytes: u8,
    undocumented: bool,
    #[serde(rename = "addressingMode")]
    addressing_mode: String,
}

struct OpCode {
    code: u8,
    len: u8,
    mnemonic: String,
    name: String,
    mode: AddressingMode,
}

fn opcode_map() -> &'static HashMap<u8, OpCode> {
    static OPCODES: OnceLock<HashMap<u8, OpCode>> = OnceLock::new();
    OPCODES.get_or_init(|| {
        let raw =
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../refdocs/opscode_defs.json"));
        let defs: Vec<OpCodeDef> =
            serde_json::from_str(raw).expect("failed to parse opscode_defs.json");
        let mut map = HashMap::new();
        for def in defs {
            let code = parse_hex_opcode(&def.opcode);
            let mode = parse_addressing_mode(&def.addressing_mode);
            let name = def.name;
            map.insert(
                code,
                OpCode {
                    code,
                    len: def.bytes,
                    mnemonic: if def.undocumented {
                        format!("*{}", name)
                    } else {
                        name.clone()
                    },
                    name,
                    mode,
                },
            );
        }
        map
    })
}

fn parse_hex_opcode(opcode: &str) -> u8 {
    let trimmed = opcode.trim_start_matches("0x");
    u8::from_str_radix(trimmed, 16).expect("invalid opcode hex")
}

fn parse_addressing_mode(mode: &str) -> AddressingMode {
    match mode {
        "Immediate" => AddressingMode::Immediate,
        "ZeroPage" => AddressingMode::ZeroPage,
        "ZeroPage_X" => AddressingMode::ZeroPage_X,
        "ZeroPage_Y" => AddressingMode::ZeroPage_Y,
        "Absolute" => AddressingMode::Absolute,
        "Absolute_X" => AddressingMode::Absolute_X,
        "Absolute_Y" => AddressingMode::Absolute_Y,
        "Indirect_X" => AddressingMode::Indirect_X,
        "Indirect_Y" => AddressingMode::Indirect_Y,
        "Accumulator" => AddressingMode::Accumulator,
        "Relative" => AddressingMode::Relative,
        "Indirect" => AddressingMode::Indirect,
        "Implied" => AddressingMode::Implied,
        other => panic!("unknown addressing mode: {}", other),
    }
}

fn get_operand_address(cpu: &mut CPU, mode: &AddressingMode, pc: u16) -> u16 {
    match mode {
        AddressingMode::Immediate => pc,
        AddressingMode::ZeroPage => cpu.mem_read(pc) as u16,
        AddressingMode::ZeroPage_X => cpu.mem_read(pc).wrapping_add(cpu.register_x) as u16,
        AddressingMode::ZeroPage_Y => cpu.mem_read(pc).wrapping_add(cpu.register_y) as u16,
        AddressingMode::Absolute => cpu.mem_read_u16(pc),
        AddressingMode::Absolute_X => cpu.mem_read_u16(pc).wrapping_add(cpu.register_x as u16),
        AddressingMode::Absolute_Y => cpu.mem_read_u16(pc).wrapping_add(cpu.register_y as u16),
        AddressingMode::Relative => {
            let offset = cpu.mem_read(pc) as i8;
            pc.wrapping_add(1).wrapping_add(offset as u16)
        }
        AddressingMode::Indirect => {
            let ptr = cpu.mem_read_u16(pc);
            let lo = cpu.mem_read(ptr);
            let hi = if ptr & 0x00FF == 0x00FF {
                cpu.mem_read(ptr & 0xFF00)
            } else {
                cpu.mem_read(ptr + 1)
            };
            ((hi as u16) << 8) | (lo as u16)
        }
        AddressingMode::Indirect_X => {
            let base = cpu.mem_read(pc);
            let ptr = base.wrapping_add(cpu.register_x);
            let lo = cpu.mem_read(ptr as u16);
            let hi = cpu.mem_read(ptr.wrapping_add(1) as u16);
            ((hi as u16) << 8) | (lo as u16)
        }
        AddressingMode::Indirect_Y => {
            let base = cpu.mem_read(pc);
            let lo = cpu.mem_read(base as u16);
            let hi = cpu.mem_read(base.wrapping_add(1) as u16);
            let deref_base = ((hi as u16) << 8) | (lo as u16);
            deref_base.wrapping_add(cpu.register_y as u16)
        }
        AddressingMode::Accumulator | AddressingMode::Implied => 0,
    }
}

pub fn trace(cpu: &mut CPU) -> String {
    let opscodes = opcode_map();

    let code = cpu.mem_read(cpu.program_counter);
    let ops = opscodes.get(&code).expect("opcode not found");

    let begin = cpu.program_counter;
    let mut hex_dump = vec![code];

    let (mem_addr, stored_value) = match ops.mode {
        AddressingMode::Immediate | AddressingMode::Implied | AddressingMode::Accumulator => (0, 0),
        _ => {
            let addr = get_operand_address(cpu, &ops.mode, begin + 1);
            (addr, cpu.mem_read(addr))
        }
    };

    let tmp = match ops.len {
        1 => match ops.code {
            0x0A | 0x4A | 0x2A | 0x6A => String::from("A "),
            _ => String::new(),
        },
        2 => {
            let address = cpu.mem_read(begin + 1);
            hex_dump.push(address);
            match ops.mode {
                AddressingMode::Immediate => format!("#${:02x}", address),
                AddressingMode::ZeroPage => format!("${:02x} = {:02x}", mem_addr, stored_value),
                AddressingMode::ZeroPage_X => format!(
                    "${:02x},X @ {:02x} = {:02x}",
                    address, mem_addr, stored_value
                ),
                AddressingMode::ZeroPage_Y => format!(
                    "${:02x},Y @ {:02x} = {:02x}",
                    address, mem_addr, stored_value
                ),
                AddressingMode::Indirect_X => format!(
                    "(${:02x},X) @ {:02x} = {:04x} = {:02x}",
                    address,
                    address.wrapping_add(cpu.register_x),
                    mem_addr,
                    stored_value
                ),
                AddressingMode::Indirect_Y => format!(
                    "(${:02x}),Y = {:04x} @ {:04x} = {:02x}",
                    address,
                    mem_addr.wrapping_sub(cpu.register_y as u16),
                    mem_addr,
                    stored_value
                ),
                AddressingMode::Relative => {
                    let target = begin.wrapping_add(2).wrapping_add(address as i8 as u16);
                    format!("${:04x}", target)
                }
                _ => panic!(
                    "unexpected addressing mode {:?} has ops-len 2. code {:02x}",
                    ops.mode, ops.code
                ),
            }
        }
        3 => {
            let address_lo = cpu.mem_read(begin + 1);
            let address_hi = cpu.mem_read(begin + 2);
            hex_dump.push(address_lo);
            hex_dump.push(address_hi);

            let address = cpu.mem_read_u16(begin + 1);

            match ops.mode {
                AddressingMode::Indirect => {
                    if ops.code == 0x6C {
                        let jmp_addr = if address & 0x00FF == 0x00FF {
                            let lo = cpu.mem_read(address);
                            let hi = cpu.mem_read(address & 0xFF00);
                            (hi as u16) << 8 | (lo as u16)
                        } else {
                            cpu.mem_read_u16(address)
                        };
                        format!("(${:04x}) = {:04x}", address, jmp_addr)
                    } else {
                        format!("${:04x}", address)
                    }
                }
                AddressingMode::Absolute => {
                    if ops.name == "JSR" || ops.name == "JMP" {
                        format!("${:04x}", mem_addr)
                    } else {
                        format!("${:04x} = {:02x}", mem_addr, stored_value)
                    }
                }
                AddressingMode::Absolute_X => format!(
                    "${:04x},X @ {:04x} = {:02x}",
                    address, mem_addr, stored_value
                ),
                AddressingMode::Absolute_Y => format!(
                    "${:04x},Y @ {:04x} = {:02x}",
                    address, mem_addr, stored_value
                ),
                _ => panic!(
                    "unexpected addressing mode {:?} has ops-len 3. code {:02x}",
                    ops.mode, ops.code
                ),
            }
        }
        _ => String::new(),
    };

    let hex_str = hex_dump
        .iter()
        .map(|z| format!("{:02x}", z))
        .collect::<Vec<String>>()
        .join(" ");
    let asm_str = format!("{:04x}  {:8} {: >4} {}", begin, hex_str, ops.mnemonic, tmp)
        .trim()
        .to_string();

    format!(
        "{:47} A:{:02x} X:{:02x} Y:{:02x} P:{:02x} SP:{:02x}",
        asm_str, cpu.register_a, cpu.register_x, cpu.register_y, cpu.status, cpu.stack_pointer,
    )
    .to_ascii_uppercase()
}
