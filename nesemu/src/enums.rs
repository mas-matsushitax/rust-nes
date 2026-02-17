#![allow(dead_code)]

#[derive(Debug)]
#[allow(non_camel_case_types)]
pub enum AddressingMode {
    Immediate,
    ZeroPage,
    ZeroPage_X,
    ZeroPage_Y,
    Absolute,
    Absolute_X,
    Absolute_Y,
    Indirect_X,
    Indirect_Y,
    Accumulator,
    Relative,
    Indirect,
    Implied,
    NoneAddressing,
}

#[derive(Debug)]
pub enum CycleCalcMode {
    None,
    Page,
    Branch,
}
