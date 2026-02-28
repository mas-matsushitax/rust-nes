#![allow(unused_variables)]

use crate::enums::{AddressingMode, CpuFlag};
use crate::traits::Mem;

use super::CPU;

impl CPU {
    /// # ADC - Add with Carry
    ///
    /// A,Z,C,N = A+M+C
    /// This instruction adds the contents of a memory location to the accumulator together with the carry bit.
    /// If overflow occurs the carry bit is set, this enables multiple byte addition to be performed.
    ///
    /// [JA]
    /// この命令は、キャリービットとともにメモリ位置の内容をアキュムレータに加算します。
    /// オーバーフローが発生した場合はキャリービットがセットされ、複数バイト加算を行えるようになります。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set if overflow in bit 7
    /// - **Zero Flag**: Set if A = 0
    /// - **Overflow Flag**: Set if sign bit is incorrect
    /// - **Negative Flag**: Set if bit 7 set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x69 | 2 | 2 | Immediate | None |
    /// | 0x65 | 2 | 3 | ZeroPage | None |
    /// | 0x75 | 2 | 4 | ZeroPage_X | None |
    /// | 0x6D | 3 | 4 | Absolute | None |
    /// | 0x7D | 3 | 4 | Absolute_X | Page |
    /// | 0x79 | 3 | 4 | Absolute_Y | Page |
    /// | 0x61 | 2 | 6 | Indirect_X | None |
    /// | 0x71 | 2 | 5 | Indirect_Y | Page |
    pub fn adc(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        let a = self.register_a;
        let carry = if self.is_set(CpuFlag::Carry) { 1u16 } else { 0u16 };

        // ADC の定義は A + M + C。
        // - A: アキュムレータ
        // - M: オペランド
        // - C: Carry フラグ (0 or 1)
        //
        // 8bit 同士を足すと最大 0x1FF になるため、u16 で計算して
        // 上位 1bit(9bit目) を Carry 判定に使う。
        let lhs = a as u16;
        let rhs = operand as u16 + carry;
        let sum16 = lhs + rhs;
        let result = (sum16 & 0x00ff) as u8;

        // Carry フラグ:
        // 「符号なし加算」で 0xFF を超えたら Carry=1。
        self.set_flag_cond(CpuFlag::Carry, sum16 > 0x00ff);

        // Overflow フラグ:
        // これは「符号付き(i8)として見たときの範囲外」を示す。
        // 加算 A + M (+C) では次のとき Overflow=1:
        // 1) A と M の符号が同じ
        // 2) 結果の符号が A と異なる
        //
        // 例:
        // - 0x50(+80) + 0x50(+80) = 0xA0(-96) -> 正 + 正 が負になり Overflow
        let a_sign = (a & 0x80) != 0;
        let m_sign = (operand & 0x80) != 0;
        let r_sign = (result & 0x80) != 0;
        let overflow = (a_sign == m_sign) && (r_sign != a_sign);
        self.set_flag_cond(CpuFlag::Overflow, overflow);

        self.register_a = result;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # AND - Logical AND
    ///
    /// A,Z,N = A&M
    /// A logical AND is performed, bit by bit, on the accumulator contents using the contents of a byte of memory.
    ///
    /// [JA]
    /// メモリ中の1バイトを使って、アキュムレータ内容に対してビットごとの論理ANDを実行します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x29 | 2 | 2 | Immediate | None |
    /// | 0x25 | 2 | 3 | ZeroPage | None |
    /// | 0x35 | 2 | 4 | ZeroPage_X | None |
    /// | 0x2D | 3 | 4 | Absolute | None |
    /// | 0x3D | 3 | 4 | Absolute_X | Page |
    /// | 0x39 | 3 | 4 | Absolute_Y | Page |
    /// | 0x21 | 2 | 6 | Indirect_X | None |
    /// | 0x31 | 2 | 5 | Indirect_Y | Page |
    pub fn and(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.register_a &= self.mem_read(addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # ASL - Arithmetic Shift Left
    ///
    /// A,Z,C,N = M*2 or M,Z,C,N = M*2
    /// This operation shifts all the bits of the accumulator or memory contents one bit left.
    /// Bit 0 is set to 0 and bit 7 is placed in the carry flag.
    /// The effect of this operation is to multiply the memory contents by 2 (ignoring 2's complement considerations), setting the carry if the result will not fit in 8 bits.
    ///
    /// [JA]
    /// この操作は、アキュムレータまたはメモリ内容のすべてのビットを1ビット左にシフトします。
    /// ビット0は0になり、ビット7はキャリーフラグに入ります。
    /// この操作の効果はメモリ内容を2倍することです（2の補数の扱いは考慮しません）。結果が8ビットに収まらない場合はキャリーがセットされます。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set to contents of old bit 7
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x0A | 1 | 2 | Accumulator | None |
    /// | 0x06 | 2 | 5 | ZeroPage | None |
    /// | 0x16 | 2 | 6 | ZeroPage_X | None |
    /// | 0x0E | 3 | 6 | Absolute | None |
    /// | 0x1E | 3 | 7 | Absolute_X | None |
    pub fn asl(&mut self, mode: &AddressingMode) {
        if mode == &AddressingMode::Accumulator {
            self.set_flag_cond(CpuFlag::Carry, self.register_a & 0x80 != 0);
            self.register_a = self.register_a << 1;
            self.update_zero_and_negative_flags(self.register_a);
        } else {
            let addr = self.get_operand_address(mode);
            let operand = self.mem_read(addr);
            self.set_flag_cond(CpuFlag::Carry, operand & 0x80 != 0);
            let result = operand << 1;
            self.mem_write(addr, result);
            self.update_zero_and_negative_flags(result);
        }
    }

    /// # BCC - Branch if Carry Clear
    ///
    /// If the carry flag is clear then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// キャリーフラグがクリアされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x90 | 2 | 2 | Relative | Branch |
    pub fn bcc(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(!self.is_set(CpuFlag::Carry));
    }

    /// # BCS - Branch if Carry Set
    ///
    /// If the carry flag is set then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// キャリーフラグがセットされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xB0 | 2 | 2 | Relative | Branch |
    pub fn bcs(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(self.is_set(CpuFlag::Carry));
    }

    /// # BEQ - Branch if Equal
    ///
    /// If the zero flag is set then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// ゼロフラグがセットされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xF0 | 2 | 2 | Relative | Branch |
    pub fn beq(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(self.is_set(CpuFlag::Zero));
    }

    /// # BIT - Bit Test
    ///
    /// A & M, N = M7, V = M6
    /// This instructions is used to test if one or more bits are set in a target memory location.
    /// The mask pattern in A is ANDed with the value in memory to set or clear the zero flag, but the result is not kept.
    /// Bits 7 and 6 of the value from memory are copied into the N and V flags.
    ///
    /// [JA]
    /// この命令は、対象メモリ位置で1つ以上のビットがセットされているかをテストするために使います。
    /// Aレジスタのマスクパターンとメモリ値のAND結果でゼロフラグをセットまたはクリアしますが、演算結果自体は保持しません。
    /// メモリ値のビット7とビット6は、それぞれNフラグとVフラグにコピーされます。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if the result if the AND is zero
    /// - **Overflow Flag**: Set to bit 6 of the memory value
    /// - **Negative Flag**: Set to bit 7 of the memory value
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x24 | 2 | 3 | ZeroPage | None |
    /// | 0x2C | 3 | 4 | Absolute | None |
    pub fn bit(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        let result = self.register_a & operand;
        self.set_flag_cond(CpuFlag::Zero, result == 0);
        self.set_flag_cond(CpuFlag::Overflow, (operand & CpuFlag::Overflow as u8) != 0);
        self.set_flag_cond(CpuFlag::Negative, (operand & CpuFlag::Negative as u8) != 0);
    }

    /// # BMI - Branch if Minus
    ///
    /// If the negative flag is set then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// ネガティブフラグがセットされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x30 | 2 | 2 | Relative | Branch |
    pub fn bmi(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(self.is_set(CpuFlag::Negative));
    }

    /// # BNE - Branch if Not Equal
    ///
    /// If the zero flag is clear then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// ゼロフラグがクリアされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xD0 | 2 | 2 | Relative | Branch |
    pub fn bne(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(!self.is_set(CpuFlag::Zero));
    }

    /// # BPL - Branch if Positive
    ///
    /// If the negative flag is clear then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// ネガティブフラグがクリアされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x10 | 2 | 2 | Relative | Branch |
    pub fn bpl(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(!self.is_set(CpuFlag::Negative));
    }

    /// # BRK - Force Interrupt
    ///
    /// The BRK instruction forces the generation of an interrupt request.
    /// The program counter and processor status are pushed on the stack then the IRQ interrupt vector at $FFFE/F is loaded into the PC and the break flag in the status set to one.
    ///
    /// [JA]
    /// BRK命令は割り込み要求の発生を強制します。
    /// プログラムカウンタとプロセッサステータスをスタックにプッシュし、次に$FFFE/FのIRQ割り込みベクタをPCへ読み込み、ステータス中のブレークフラグを1に設定します。
    ///
    /// ## Affected Flags
    /// - **Break Command**: Set to 1
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x00 | 1 | 7 | Implied | None |
    pub fn brk(&mut self, mode: &AddressingMode) {
        let _ = mode;

        // BRK のオペコード自体は 1 バイトだが、6502 では内部動作上
        // 「次バイトを埋め込みオペランドとして読み飛ばす命令」として扱われる。
        // そのため復帰先としてスタックへ積まれる PC は
        // 「opcode fetch 後の PC（= 次バイト位置）」ではなく、さらに +1 した位置になる。
        // 結果として BRK は実質的に 2 バイト命令相当の戻り先を保存する。
        let return_addr = self.program_counter.wrapping_add(1);
        self.stack_push_u16(return_addr);

        // スタックへ積むステータスは B/U ビットを 1 として扱う。
        // BRK/PHP 由来の push では B=1 が識別情報として使われる。
        let pushed_status = self.status | CpuFlag::Break as u8 | CpuFlag::Unused as u8;
        self.stack_push(pushed_status);

        // 割り込み処理中状態に入るため I フラグをセット。
        self.set_flag(CpuFlag::InterruptDisable);
        // BRK 命令の仕様として Break フラグをセットする。
        self.set_flag(CpuFlag::Break);

        // IRQ/BRK ベクタ ($FFFE/$FFFF) を新しい PC とする。
        self.program_counter = self.mem_read_u16(0xFFFE);
    }

    /// # BVC - Branch if Overflow Clear
    ///
    /// If the overflow flag is clear then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// オーバーフローフラグがクリアされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x50 | 2 | 2 | Relative | Branch |
    pub fn bvc(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(!self.is_set(CpuFlag::Overflow));
    }

    /// # BVS - Branch if Overflow Set
    ///
    /// If the overflow flag is set then add the relative displacement to the program counter to cause a branch to a new location.
    ///
    /// [JA]
    /// オーバーフローフラグがセットされている場合、相対変位をプログラムカウンタに加算して新しい位置へ分岐します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x70 | 2 | 2 | Relative | Branch |
    pub fn bvs(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.branch_cond(self.is_set(CpuFlag::Overflow));
    }

    /// # CLC - Clear Carry Flag
    ///
    /// C = 0
    /// Set the carry flag to zero.
    ///
    /// [JA]
    /// キャリーフラグを0にします。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set to 0
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x18 | 1 | 2 | Implied | None |
    pub fn clc(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.clear_flag(CpuFlag::Carry);
    }

    /// # CLD - Clear Decimal Mode
    ///
    /// D = 0
    /// Sets the decimal mode flag to zero.
    ///
    /// [JA]
    /// デシマルモードフラグを0にします。
    ///
    /// ## Affected Flags
    /// - **Decimal Mode Flag**: Set to 0
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xD8 | 1 | 2 | Implied | None |
    pub fn cld(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.clear_flag(CpuFlag::Decimal);
    }

    /// # CLI - Clear Interrupt Disable
    ///
    /// I = 0
    /// Clears the interrupt disable flag allowing normal interrupt requests to be serviced.
    ///
    /// [JA]
    /// 割り込み禁止フラグをクリアし、通常の割り込み要求を受け付けられるようにします。
    ///
    /// ## Affected Flags
    /// - **Interrupt Disable**: Set to 0
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x58 | 1 | 2 | Implied | None |
    pub fn cli(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.clear_flag(CpuFlag::InterruptDisable);
    }

    /// # CLV - Clear Overflow Flag
    ///
    /// V = 0
    /// Clears the overflow flag.
    ///
    /// [JA]
    /// オーバーフローフラグをクリアします。
    ///
    /// ## Affected Flags
    /// - **Overflow Flag**: Set to 0
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xB8 | 1 | 2 | Implied | None |
    pub fn clv(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.clear_flag(CpuFlag::Overflow);
    }

    /// # CMP - Compare
    ///
    /// Z,C,N = A-M
    /// This instruction compares the contents of the accumulator with another memory held value and sets the zero and carry flags as appropriate.
    ///
    /// [JA]
    /// この命令はアキュムレータの内容をメモリ上の値と比較し、結果に応じてゼロフラグとキャリーフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set if A >= M
    /// - **Zero Flag**: Set if A = M
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xC9 | 2 | 2 | Immediate | None |
    /// | 0xC5 | 2 | 3 | ZeroPage | None |
    /// | 0xD5 | 2 | 4 | ZeroPage_X | None |
    /// | 0xCD | 3 | 4 | Absolute | None |
    /// | 0xDD | 3 | 4 | Absolute_X | Page |
    /// | 0xD9 | 3 | 4 | Absolute_Y | Page |
    /// | 0xC1 | 2 | 6 | Indirect_X | None |
    /// | 0xD1 | 2 | 5 | Indirect_Y | Page |
    pub fn cmp(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        self.compare(operand, self.register_a);
    }

    /// # CPX - Compare X Register
    ///
    /// Z,C,N = X-M
    /// This instruction compares the contents of the X register with another memory held value and sets the zero and carry flags as appropriate.
    ///
    /// [JA]
    /// この命令はXレジスタの内容をメモリ上の値と比較し、結果に応じてゼロフラグとキャリーフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set if X >= M
    /// - **Zero Flag**: Set if X = M
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xE0 | 2 | 2 | Immediate | None |
    /// | 0xE4 | 2 | 3 | ZeroPage | None |
    /// | 0xEC | 3 | 4 | Absolute | None |
    pub fn cpx(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        self.compare(operand, self.register_x);
    }

    /// # CPY - Compare Y Register
    ///
    /// Z,C,N = Y-M
    /// This instruction compares the contents of the Y register with another memory held value and sets the zero and carry flags as appropriate.
    ///
    /// [JA]
    /// この命令はYレジスタの内容をメモリ上の値と比較し、結果に応じてゼロフラグとキャリーフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set if Y >= M
    /// - **Zero Flag**: Set if Y = M
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xC0 | 2 | 2 | Immediate | None |
    /// | 0xC4 | 2 | 3 | ZeroPage | None |
    /// | 0xCC | 3 | 4 | Absolute | None |
    pub fn cpy(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        self.compare(operand, self.register_y);
    }

    /// # DEC - Decrement Memory
    ///
    /// M,Z,N = M-1
    /// Subtracts one from the value held at a specified memory location setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// 指定したメモリ位置の値から1を減算し、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if result is zero
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xC6 | 2 | 5 | ZeroPage | None |
    /// | 0xD6 | 2 | 6 | ZeroPage_X | None |
    /// | 0xCE | 3 | 6 | Absolute | None |
    /// | 0xDE | 3 | 7 | Absolute_X | None |
    pub fn dec(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        let result = operand.wrapping_sub(1);
        self.mem_write(addr, result);
        
        self.update_zero_and_negative_flags(result);
    }

    /// # DEX - Decrement X Register
    ///
    /// X,Z,N = X-1
    /// Subtracts one from the X register setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// Xレジスタから1を減算し、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if X is zero
    /// - **Negative Flag**: Set if bit 7 of X is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xCA | 1 | 2 | Implied | None |
    pub fn dex(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_x = self.register_x.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// # DEY - Decrement Y Register
    ///
    /// Y,Z,N = Y-1
    /// Subtracts one from the Y register setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// Yレジスタから1を減算し、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if Y is zero
    /// - **Negative Flag**: Set if bit 7 of Y is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x88 | 1 | 2 | Implied | None |
    pub fn dey(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_y = self.register_y.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.register_y);
    }

    /// # EOR - Exclusive OR
    ///
    /// A,Z,N = A^M
    /// An exclusive OR is performed, bit by bit, on the accumulator contents using the contents of a byte of memory.
    ///
    /// [JA]
    /// メモリ中の1バイトを使って、アキュムレータ内容に対してビットごとの排他的ORを実行します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x49 | 2 | 2 | Immediate | None |
    /// | 0x45 | 2 | 3 | ZeroPage | None |
    /// | 0x55 | 2 | 4 | ZeroPage_X | None |
    /// | 0x4D | 3 | 4 | Absolute | None |
    /// | 0x5D | 3 | 4 | Absolute_X | Page |
    /// | 0x59 | 3 | 4 | Absolute_Y | Page |
    /// | 0x41 | 2 | 6 | Indirect_X | None |
    /// | 0x51 | 2 | 5 | Indirect_Y | Page |
    pub fn eor(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        self.register_a = self.register_a ^ operand;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # INC - Increment Memory
    ///
    /// M,Z,N = M+1
    /// Adds one to the value held at a specified memory location setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// 指定したメモリ位置の値に1を加算し、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if result is zero
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xE6 | 2 | 5 | ZeroPage | None |
    /// | 0xF6 | 2 | 6 | ZeroPage_X | None |
    /// | 0xEE | 3 | 6 | Absolute | None |
    /// | 0xFE | 3 | 7 | Absolute_X | None |
    pub fn inc(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        let result = operand.wrapping_add(1);
        self.mem_write(addr, result);
        self.update_zero_and_negative_flags(result);
    }

    /// # INX - Increment X Register
    ///
    /// X,Z,N = X+1
    /// Adds one to the X register setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// Xレジスタに1を加算し、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if X is zero
    /// - **Negative Flag**: Set if bit 7 of X is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xE8 | 1 | 2 | Implied | None |
    pub fn inx(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_x = self.register_x.wrapping_add(1);
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// # INY - Increment Y Register
    ///
    /// Y,Z,N = Y+1
    /// Adds one to the Y register setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// Yレジスタに1を加算し、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if Y is zero
    /// - **Negative Flag**: Set if bit 7 of Y is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xC8 | 1 | 2 | Implied | None |
    pub fn iny(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_y = self.register_y.wrapping_add(1);
        self.update_zero_and_negative_flags(self.register_y);
    }

    /// # JMP - Jump
    ///
    /// Sets the program counter to the address specified by the operand.
    ///
    /// [JA]
    /// オペランドで指定されたアドレスをプログラムカウンタに設定します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x4C | 3 | 3 | Absolute | None |
    /// | 0x6C | 3 | 5 | Indirect | None |
    pub fn jmp(&mut self, mode: &AddressingMode) {
        let target = self.get_operand_address(mode);

        // このプロジェクトでは cpu_call.rs が 3バイト命令分として実行後に PC を +2 する。
        // その加算と合成して最終的に target に着地させるため、ここでは一旦 (target - 2) を置く。
        self.program_counter = target.wrapping_sub(2);
    }

    /// # JSR - Jump to Subroutine
    ///
    /// The JSR instruction pushes the address (minus one) of the return point on to the stack and then sets the program counter to the target memory address.
    ///
    /// [JA]
    /// JSR命令は復帰先アドレス（-1）をスタックにプッシュし、その後プログラムカウンタを対象メモリアドレスに設定します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x20 | 3 | 6 | Absolute | None |
    pub fn jsr(&mut self, mode: &AddressingMode) {
        let target = self.get_operand_address(mode);

        // JSR の「-1」は 6502 仕様の表現で、戻り時に PC を +1 する RTS と対になっている。
        // 現在の実装では opcode fetch 後の PC を使うため、この時点の self.program_counter は
        // 「オペランド先頭」を指す。3バイト命令 JSR の次命令は (PC + 2) なので、
        // スタックには (PC + 1) を積むと「次命令アドレス - 1」になり仕様と一致する。
        let return_addr = self.program_counter.wrapping_add(1);
        self.stack_push_u16(return_addr);

        // このプロジェクトでは cpu_call.rs が 3バイト命令分として実行後に PC を +2 する。
        // その加算と合成して最終的に target に着地させるため、ここでは一旦 (target - 2) を置く。
        self.program_counter = target.wrapping_sub(2);
    }

    /// # LDA - Load Accumulator
    ///
    /// A,Z,N = M
    /// Loads a byte of memory into the accumulator setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// メモリの1バイトをアキュムレータに読み込み、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of A is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xA9 | 2 | 2 | Immediate | None |
    /// | 0xA5 | 2 | 3 | ZeroPage | None |
    /// | 0xB5 | 2 | 4 | ZeroPage_X | None |
    /// | 0xAD | 3 | 4 | Absolute | None |
    /// | 0xBD | 3 | 4 | Absolute_X | Page |
    /// | 0xB9 | 3 | 4 | Absolute_Y | Page |
    /// | 0xA1 | 2 | 6 | Indirect_X | None |
    /// | 0xB1 | 2 | 5 | Indirect_Y | Page |
    pub fn lda(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.register_a = self.mem_read(addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # LDX - Load X Register
    ///
    /// X,Z,N = M
    /// Loads a byte of memory into the X register setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// メモリの1バイトをXレジスタに読み込み、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if X = 0
    /// - **Negative Flag**: Set if bit 7 of X is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xA2 | 2 | 2 | Immediate | None |
    /// | 0xA6 | 2 | 3 | ZeroPage | None |
    /// | 0xB6 | 2 | 4 | ZeroPage_Y | None |
    /// | 0xAE | 3 | 4 | Absolute | None |
    /// | 0xBE | 3 | 4 | Absolute_Y | Page |
    pub fn ldx(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.register_x = self.mem_read(addr);
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// # LDY - Load Y Register
    ///
    /// Y,Z,N = M
    /// Loads a byte of memory into the Y register setting the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// メモリの1バイトをYレジスタに読み込み、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if Y = 0
    /// - **Negative Flag**: Set if bit 7 of Y is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xA0 | 2 | 2 | Immediate | None |
    /// | 0xA4 | 2 | 3 | ZeroPage | None |
    /// | 0xB4 | 2 | 4 | ZeroPage_X | None |
    /// | 0xAC | 3 | 4 | Absolute | None |
    /// | 0xBC | 3 | 4 | Absolute_X | Page |
    pub fn ldy(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.register_y = self.mem_read(addr);
        self.update_zero_and_negative_flags(self.register_y);
    }

    /// # LSR - Logical Shift Right
    ///
    /// A,C,Z,N = A/2 or M,C,Z,N = M/2
    /// Each of the bits in A or M is shift one place to the right.
    /// The bit that was in bit 0 is shifted into the carry flag.
    /// Bit 7 is set to zero.
    ///
    /// [JA]
    /// AまたはMの各ビットを1ビット右へシフトします。
    /// もとのビット0はキャリーフラグへ移されます。
    /// ビット7は0になります。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set to contents of old bit 0
    /// - **Zero Flag**: Set if result = 0
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x4A | 1 | 2 | Accumulator | None |
    /// | 0x46 | 2 | 5 | ZeroPage | None |
    /// | 0x56 | 2 | 6 | ZeroPage_X | None |
    /// | 0x4E | 3 | 6 | Absolute | None |
    /// | 0x5E | 3 | 7 | Absolute_X | None |
    pub fn lsr(&mut self, mode: &AddressingMode) {
        if mode == &AddressingMode::Accumulator {
            let bit0 = self.register_a & 0x01;
            self.set_flag_cond(CpuFlag::Carry, bit0 == 1);
            self.register_a >>= 1;
            self.update_zero_and_negative_flags(self.register_a);
        } else {
            let addr = self.get_operand_address(mode);
            let operand = self.mem_read(addr);
            let bit0 = operand & 0x01;
            self.set_flag_cond(CpuFlag::Carry, bit0 == 1);
            let result = operand >> 1;
            self.mem_write(addr, result);
            self.update_zero_and_negative_flags(result);
        }
    }

    /// # NOP - No Operation
    ///
    /// The NOP instruction causes no changes to the processor other than the normal incrementing of the program counter to the next instruction.
    ///
    /// [JA]
    /// NOP命令は、次命令へ進む通常のプログラムカウンタ増加以外に、プロセッサ状態を変更しません。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xEA | 1 | 2 | Implied | None |
    /// | 0x04 | 2 | 3 | ZeroPage | None |
    /// | 0x14 | 2 | 4 | ZeroPage_X | None |
    /// | 0x34 | 2 | 4 | ZeroPage_X | None |
    /// | 0x44 | 2 | 3 | ZeroPage | None |
    /// | 0x54 | 2 | 4 | ZeroPage_X | None |
    /// | 0x64 | 2 | 3 | ZeroPage | None |
    /// | 0x74 | 2 | 4 | ZeroPage_X | None |
    /// | 0x80 | 2 | 2 | Immediate | None |
    /// | 0x82 | 2 | 2 | Immediate | None |
    /// | 0x89 | 2 | 2 | Immediate | None |
    /// | 0xC2 | 2 | 2 | Immediate | None |
    /// | 0xD4 | 2 | 4 | ZeroPage_X | None |
    /// | 0xE2 | 2 | 2 | Immediate | None |
    /// | 0xF4 | 2 | 4 | ZeroPage_X | None |
    /// | 0x1A | 1 | 2 | Implied | None |
    /// | 0x3A | 1 | 2 | Implied | None |
    /// | 0x5A | 1 | 2 | Implied | None |
    /// | 0x7A | 1 | 2 | Implied | None |
    /// | 0xDA | 1 | 2 | Implied | None |
    /// | 0xFA | 1 | 2 | Implied | None |
    /// | 0x0C | 3 | 4 | Absolute | None |
    /// | 0x1C | 3 | 4 | Absolute_X | Page |
    /// | 0x3C | 3 | 4 | Absolute_X | Page |
    /// | 0x5C | 3 | 4 | Absolute_X | Page |
    /// | 0x7C | 3 | 4 | Absolute_X | Page |
    /// | 0xDC | 3 | 4 | Absolute_X | Page |
    /// | 0xFC | 3 | 4 | Absolute_X | Page |
    pub fn nop(&mut self, mode: &AddressingMode) {
        let _ = mode;
        // 何もしない
    }

    /// # ORA - Logical Inclusive OR
    ///
    /// A,Z,N = A|M
    /// An inclusive OR is performed, bit by bit, on the accumulator contents using the contents of a byte of memory.
    ///
    /// [JA]
    /// メモリ中の1バイトを使って、アキュムレータ内容に対してビットごとの論理ORを実行します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x09 | 2 | 2 | Immediate | None |
    /// | 0x05 | 2 | 3 | ZeroPage | None |
    /// | 0x15 | 2 | 4 | ZeroPage_X | None |
    /// | 0x0D | 3 | 4 | Absolute | None |
    /// | 0x1D | 3 | 4 | Absolute_X | Page |
    /// | 0x19 | 3 | 4 | Absolute_Y | Page |
    /// | 0x01 | 2 | 6 | Indirect_X | None |
    /// | 0x11 | 2 | 5 | Indirect_Y | Page |
    pub fn ora(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        self.register_a = self.register_a | operand;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # PHA - Push Accumulator
    ///
    /// Pushes a copy of the accumulator on to the stack.
    ///
    /// [JA]
    /// アキュムレータのコピーをスタックへプッシュします。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x48 | 1 | 3 | Implied | None |
    pub fn pha(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.stack_push(self.register_a);
    }

    /// # PHP - Push Processor Status
    ///
    /// Pushes a copy of the status flags on to the stack.
    ///
    /// [JA]
    /// ステータスフラグのコピーをスタックへプッシュします。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x08 | 1 | 3 | Implied | None |
    pub fn php(&mut self, mode: &AddressingMode) {
        let _ = mode;
        // PHP はスタックへ押す値に B(Brake) と U(Unused) を立てるのが 6502 の仕様。
        // CPU内部の status には B が常に反映されるわけではないため、push 時に明示的に OR する。
        let pushed_status = self.status | (CpuFlag::Break as u8) | (CpuFlag::Unused as u8);
        self.stack_push(pushed_status);
    }

    /// # PLA - Pull Accumulator
    ///
    /// Pulls an 8 bit value from the stack and into the accumulator.
    /// The zero and negative flags are set as appropriate.
    ///
    /// [JA]
    /// スタックから8ビット値を取り出してアキュムレータに読み込みます。
    /// 結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of A is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x68 | 1 | 4 | Implied | None |
    pub fn pla(&mut self, mode: &AddressingMode) {
        let _ = mode;
        let stack_value = self.stack_pop();
        self.register_a = stack_value;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # PLP - Pull Processor Status
    ///
    /// Pulls an 8 bit value from the stack and into the processor flags.
    /// The flags will take on new states as determined by the value pulled.
    ///
    /// [JA]
    /// スタックから8ビット値を取り出してプロセッサフラグへ読み込みます。
    /// フラグは取り出した値に応じた新しい状態になります。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set from stack
    /// - **Zero Flag**: Set from stack
    /// - **Interrupt Disable**: Set from stack
    /// - **Decimal Mode Flag**: Set from stack
    /// - **Break Command**: Set from stack
    /// - **Overflow Flag**: Set from stack
    /// - **Negative Flag**: Set from stack
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x28 | 1 | 4 | Implied | None |
    pub fn plp(&mut self, mode: &AddressingMode) {
        let _ = mode;
        let popped = self.stack_pop();
        // PLP はスタックから復元した値のうち、B は 0 にし U は 1 にするのが 6502 の仕様。
        self.status = (popped & !(CpuFlag::Break as u8)) | (CpuFlag::Unused as u8);
    }

    /// # ROL - Rotate Left
    ///
    /// Move each of the bits in either A or M one place to the left.
    /// Bit 0 is filled with the current value of the carry flag whilst the old bit 7 becomes the new carry flag value.
    ///
    /// [JA]
    /// AまたはMの各ビットを1ビット左へ移動します。
    /// ビット0には現在のキャリーフラグ値が入り、もとのビット7は新しいキャリーフラグ値になります。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set to contents of old bit 7
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x2A | 1 | 2 | Accumulator | None |
    /// | 0x26 | 2 | 5 | ZeroPage | None |
    /// | 0x36 | 2 | 6 | ZeroPage_X | None |
    /// | 0x2E | 3 | 6 | Absolute | None |
    /// | 0x3E | 3 | 7 | Absolute_X | None |
    pub fn rol(&mut self, mode: &AddressingMode) {
        let carry = if self.is_set(CpuFlag::Carry) {1u8} else {0u8};

        if mode == &AddressingMode::Accumulator {
            self.set_flag_cond(CpuFlag::Carry, self.register_a & 0x80 != 0);
            self.register_a = self.register_a << 1;
            self.register_a |= carry;
            self.update_zero_and_negative_flags(self.register_a);
        } else {
            let addr = self.get_operand_address(mode);
            let operand = self.mem_read(addr);
            self.set_flag_cond(CpuFlag::Carry, operand & 0x80 != 0);
            let mut result = operand << 1;
            result |= carry;
            self.mem_write(addr, result);
            self.update_zero_and_negative_flags(result);
        }
    }

    /// # ROR - Rotate Right
    ///
    /// Move each of the bits in either A or M one place to the right.
    /// Bit 7 is filled with the current value of the carry flag whilst the old bit 0 becomes the new carry flag value.
    ///
    /// [JA]
    /// AまたはMの各ビットを1ビット右へ移動します。
    /// ビット7には現在のキャリーフラグ値が入り、もとのビット0は新しいキャリーフラグ値になります。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set to contents of old bit 0
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of the result is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x6A | 1 | 2 | Accumulator | None |
    /// | 0x66 | 2 | 5 | ZeroPage | None |
    /// | 0x76 | 2 | 6 | ZeroPage_X | None |
    /// | 0x6E | 3 | 6 | Absolute | None |
    /// | 0x7E | 3 | 7 | Absolute_X | None |
    pub fn ror(&mut self, mode: &AddressingMode) {
        let carry = if self.is_set(CpuFlag::Carry) { 1u8 } else { 0u8 };

        if mode == &AddressingMode::Accumulator {
            let bit0 = self.register_a & 0x01;
            self.set_flag_cond(CpuFlag::Carry, bit0 == 1);
            self.register_a >>= 1;
            self.register_a |= carry << 7;
            self.update_zero_and_negative_flags(self.register_a);
        } else {
            let addr = self.get_operand_address(mode);
            let operand = self.mem_read(addr);
            let bit0 = operand & 0x01;
            self.set_flag_cond(CpuFlag::Carry, bit0 == 1);
            let mut result = operand >> 1;
            result |= carry << 7;
            self.mem_write(addr, result);
            self.update_zero_and_negative_flags(result);
        }
    }

    /// # RTI - Return from Interrupt
    ///
    /// The RTI instruction is used at the end of an interrupt processing routine.
    /// It pulls the processor flags from the stack followed by the program counter.
    ///
    /// [JA]
    /// RTI命令は割り込み処理ルーチンの末尾で使用します。
    /// スタックからプロセッサフラグを取り出し、その後プログラムカウンタを取り出します。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set from stack
    /// - **Zero Flag**: Set from stack
    /// - **Interrupt Disable**: Set from stack
    /// - **Decimal Mode Flag**: Set from stack
    /// - **Break Command**: Set from stack
    /// - **Overflow Flag**: Set from stack
    /// - **Negative Flag**: Set from stack
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x40 | 1 | 6 | Implied | None |
    pub fn rti(&mut self, mode: &AddressingMode) {
        let _ = mode;
        let popped = self.stack_pop();
        // スタックから復元した値のうち、B は 0 にし U は 1 にするのが 6502 の仕様。
        self.status = (popped & !(CpuFlag::Break as u8)) | (CpuFlag::Unused as u8);

        let return_addr = self.stack_pop_u16();
        self.program_counter = return_addr;
    }

    /// # RTS - Return from Subroutine
    ///
    /// The RTS instruction is used at the end of a subroutine to return to the calling routine.
    /// It pulls the program counter (minus one) from the stack.
    ///
    /// [JA]
    /// RTS命令はサブルーチンの末尾で使用し、呼び出し元ルーチンへ戻ります。
    /// スタックからプログラムカウンタ（-1）を取り出します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x60 | 1 | 6 | Implied | None |
    pub fn rts(&mut self, mode: &AddressingMode) {
        // RTS は「スタック上の戻り先アドレス（次命令 - 1）」を取り出してから
        // +1 した値へ分岐するのが 6502 仕様。
        //
        // この +1 は JSR と対になっている。
        // - JSR 側は「次命令アドレス - 1」をスタックへ積む
        // - RTS 側はそれを取り出して +1 し、正しい次命令へ戻る
        //
        // そのため、コメント上の「-1」はスタックに保存される値の説明であり、
        // RTS 実装としては +1 するのが正しい。
        let return_addr = self.stack_pop_u16();
        self.program_counter = return_addr.wrapping_add(1);
    }

    /// # SBC - Subtract with Carry
    ///
    /// A,Z,C,N = A-M-(1-C)
    /// This instruction subtracts the contents of a memory location to the accumulator together with the not of the carry bit.
    /// If overflow occurs the carry bit is clear, this enables multiple byte subtraction to be performed.
    ///
    /// [JA]
    /// この命令は、キャリービットの否定値とともにメモリ位置の内容をアキュムレータから減算します。
    /// オーバーフローが発生した場合はキャリービットがクリアされ、複数バイト減算を行えるようになります。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Clear if overflow in bit 7
    /// - **Zero Flag**: Set if A = 0
    /// - **Overflow Flag**: Set if sign bit is incorrect
    /// - **Negative Flag**: Set if bit 7 set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xE9 | 2 | 2 | Immediate | None |
    /// | 0xE5 | 2 | 3 | ZeroPage | None |
    /// | 0xF5 | 2 | 4 | ZeroPage_X | None |
    /// | 0xED | 3 | 4 | Absolute | None |
    /// | 0xFD | 3 | 4 | Absolute_X | Page |
    /// | 0xF9 | 3 | 4 | Absolute_Y | Page |
    /// | 0xE1 | 2 | 6 | Indirect_X | None |
    /// | 0xF1 | 2 | 5 | Indirect_Y | Page |
    /// | 0xEB | 2 | 2 | Immediate | None |
    pub fn sbc(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        let a = self.register_a;

        // SBC の定義は A - M - (1 - C)。
        // C=1 は「borrow なし」、C=0 は「borrow あり」を意味するため、
        // 実際に引く量は operand + borrow になる。
        let carry = if self.is_set(CpuFlag::Carry) { 1u16 } else { 0u16 };
        let borrow = 1u16 - carry;

        // 8bit 減算をわかりやすく表現するため、
        // まず u16 へ拡張して「何を引くか」を明示し、最後に下位 8bit を結果とする。
        let minuend = a as u16;
        let subtrahend = operand as u16 + borrow;
        let result16 = minuend.wrapping_sub(subtrahend);
        let result = (result16 & 0x00ff) as u8;

        // Carry フラグは「borrow が発生しなかったか」を示す。
        // すなわち minuend >= subtrahend のとき Carry=1。
        self.set_flag_cond(CpuFlag::Carry, minuend >= subtrahend);

        // Overflow は「符号付き(i8)として見たときの範囲外」を表す。
        // 減算 A - M では、
        // 1) A と M の符号が異なる
        // 2) 結果の符号が A と異なる
        // の両方を満たすときに発生する。
        let a_sign = (a & 0x80) != 0;
        let m_sign = (operand & 0x80) != 0;
        let r_sign = (result & 0x80) != 0;
        let overflow = (a_sign != m_sign) && (r_sign != a_sign);
        self.set_flag_cond(CpuFlag::Overflow, overflow);

        self.register_a = result;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # SEC - Set Carry Flag
    ///
    /// C = 1
    /// Set the carry flag to one.
    ///
    /// [JA]
    /// キャリーフラグを1にします。
    ///
    /// ## Affected Flags
    /// - **Carry Flag**: Set to 1
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x38 | 1 | 2 | Implied | None |
    pub fn sec(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.set_flag(CpuFlag::Carry);
    }

    /// # SED - Set Decimal Flag
    ///
    /// D = 1
    /// Set the decimal mode flag to one.
    ///
    /// [JA]
    /// デシマルモードフラグを1にします。
    ///
    /// ## Affected Flags
    /// - **Decimal Mode Flag**: Set to 1
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xF8 | 1 | 2 | Implied | None |
    pub fn sed(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.set_flag(CpuFlag::Decimal);
    }

    /// # SEI - Set Interrupt Disable
    ///
    /// I = 1
    /// Set the interrupt disable flag to one.
    ///
    /// [JA]
    /// 割り込み禁止フラグを1にします。
    ///
    /// ## Affected Flags
    /// - **Interrupt Disable**: Set to 1
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x78 | 1 | 2 | Implied | None |
    pub fn sei(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.set_flag(CpuFlag::InterruptDisable);
    }

    /// # STA - Store Accumulator
    ///
    /// M = A
    /// Stores the contents of the accumulator into memory.
    ///
    /// [JA]
    /// アキュムレータの内容をメモリへ格納します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x85 | 2 | 3 | ZeroPage | None |
    /// | 0x95 | 2 | 4 | ZeroPage_X | None |
    /// | 0x8D | 3 | 4 | Absolute | None |
    /// | 0x9D | 3 | 5 | Absolute_X | None |
    /// | 0x99 | 3 | 5 | Absolute_Y | None |
    /// | 0x81 | 2 | 6 | Indirect_X | None |
    /// | 0x91 | 2 | 6 | Indirect_Y | None |
    pub fn sta(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.mem_write(addr, self.register_a);
    }

    /// # STX - Store X Register
    ///
    /// M = X
    /// Stores the contents of the X register into memory.
    ///
    /// [JA]
    /// Xレジスタの内容をメモリへ格納します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x86 | 2 | 3 | ZeroPage | None |
    /// | 0x96 | 2 | 4 | ZeroPage_Y | None |
    /// | 0x8E | 3 | 4 | Absolute | None |
    pub fn stx(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.mem_write(addr, self.register_x);
    }

    /// # STY - Store Y Register
    ///
    /// M = Y
    /// Stores the contents of the Y register into memory.
    ///
    /// [JA]
    /// Yレジスタの内容をメモリへ格納します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x84 | 2 | 3 | ZeroPage | None |
    /// | 0x94 | 2 | 4 | ZeroPage_X | None |
    /// | 0x8C | 3 | 4 | Absolute | None |
    pub fn sty(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.mem_write(addr, self.register_y);
    }

    /// # TAX - Transfer Accumulator to X
    ///
    /// X = A
    /// Copies the current contents of the accumulator into the X register and sets the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// アキュムレータの現在値をXレジスタへコピーし、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if X = 0
    /// - **Negative Flag**: Set if bit 7 of X is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xAA | 1 | 2 | Implied | None |
    pub fn tax(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_x = self.register_a;
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// # TAY - Transfer Accumulator to Y
    ///
    /// Y = A
    /// Copies the current contents of the accumulator into the Y register and sets the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// アキュムレータの現在値をYレジスタへコピーし、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if Y = 0
    /// - **Negative Flag**: Set if bit 7 of Y is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xA8 | 1 | 2 | Implied | None |
    pub fn tay(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_y = self.register_a;
        self.update_zero_and_negative_flags(self.register_y);
    }

    /// # TSX - Transfer Stack Pointer to X
    ///
    /// X = S
    /// Copies the current contents of the stack register into the X register and sets the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// スタックレジスタの現在値をXレジスタへコピーし、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if X = 0
    /// - **Negative Flag**: Set if bit 7 of X is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xBA | 1 | 2 | Implied | None |
    pub fn tsx(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_x = self.stack_pointer;
        self.update_zero_and_negative_flags(self.register_x);
    }

    /// # TXA - Transfer X to Accumulator
    ///
    /// A = X
    /// Copies the current contents of the X register into the accumulator and sets the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// Xレジスタの現在値をアキュムレータへコピーし、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of A is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x8A | 1 | 2 | Implied | None |
    pub fn txa(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_a = self.register_x;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # TXS - Transfer X to Stack Pointer
    ///
    /// S = X
    /// Copies the current contents of the X register into the stack register.
    ///
    /// [JA]
    /// Xレジスタの現在値をスタックレジスタへコピーします。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x9A | 1 | 2 | Implied | None |
    pub fn txs(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.stack_pointer = self.register_x;
    }

    /// # TYA - Transfer Y to Accumulator
    ///
    /// A = Y
    /// Copies the current contents of the Y register into the accumulator and sets the zero and negative flags as appropriate.
    ///
    /// [JA]
    /// Yレジスタの現在値をアキュムレータへコピーし、結果に応じてゼロフラグとネガティブフラグを設定します。
    ///
    /// ## Affected Flags
    /// - **Zero Flag**: Set if A = 0
    /// - **Negative Flag**: Set if bit 7 of A is set
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x98 | 1 | 2 | Implied | None |
    pub fn tya(&mut self, mode: &AddressingMode) {
        let _ = mode;
        self.register_a = self.register_y;
        self.update_zero_and_negative_flags(self.register_a);
    }

    /// # ANC
    ///
    /// Does AND #i, setting N and Z based on the result. Then it copies N (bit 7) to C.
    ///
    /// [JA]
    /// AND #i を実行し、結果に応じて N/Z を設定。その後 N(ビット7) を C にコピーする。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Copy of N (bit 7)
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x0B | 2 | 2 | Immediate | None |
    /// | 0x2B | 2 | 2 | Immediate | None |
    pub fn anc(&mut self, mode: &AddressingMode) {
        todo!("anc");
    }

    /// # SAX
    ///
    /// Stores the bitwise AND of A and X. No flags are affected.
    ///
    /// [JA]
    /// A と X の AND をメモリに格納。フラグは影響しない。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x87 | 2 | 3 | ZeroPage | None |
    /// | 0x97 | 2 | 4 | ZeroPage_Y | None |
    /// | 0x83 | 2 | 6 | Indirect_X | None |
    /// | 0x8F | 3 | 4 | Absolute | None |
    pub fn sax(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let result = self.register_a & self.register_x;
        self.mem_write(addr, result);
    }

    /// # ARR
    ///
    /// Similar to AND #i then ROR A, except sets the flags differently. N and Z are normal, but C is bit 6 and V is bit 6 xor bit 5.
    ///
    /// [JA]
    /// AND #i の後に ROR A を行うのに近いが、フラグの扱いが異なる。N/Z は通常通り、C はビット6、V はビット6 XOR ビット5。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set to bit 6
    /// - **Overflow Flag**: Set to bit6 XOR bit5
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x6B | 2 | 2 | Immediate | None |
    pub fn arr(&mut self, mode: &AddressingMode) {
        todo!("arr");
    }

    /// # ASR
    ///
    /// Equivalent to AND #i then LSR A.
    ///
    /// [JA]
    /// AND #i の後に LSR A を行うのと同等。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set to bit 0 of original A
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x4B | 2 | 2 | Immediate | None |
    pub fn asr(&mut self, mode: &AddressingMode) {
        todo!("asr");
    }

    /// # LXA
    ///
    /// AND byte with accumulator, then transfer accumulator to X register.
    ///
    /// [JA]
    /// メモリの1バイトとアキュムレータでANDを取り、次にアキュムレータをXレジスタへ転送します。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Undocumented
    /// - **Zero Flag**: Undocumented
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xAB | 2 | 2 | Immediate | None |
    pub fn lxa(&mut self, mode: &AddressingMode) {
        todo!("lxa");
    }

    /// # SHA
    ///
    /// AND X register with accumulator then AND result with 7 and store in memory.
    ///
    /// [JA]
    /// XレジスタとアキュムレータでANDを取り、その結果を7とANDしてメモリへ格納します。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x9F | 3 | 5 | Absolute_Y | None |
    /// | 0x93 | 2 | 6 | Indirect_Y | None |
    pub fn sha(&mut self, mode: &AddressingMode) {
        todo!("sha");
    }

    /// # SBX
    ///
    /// Sets X to (A AND X) - #value without borrow, and updates N, Z, C. Also called SBX.
    ///
    /// [JA]
    /// X = (A AND X) - 即値(借り無し) として計算し、N/Z/C を更新。SBX とも呼ばれる。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set if no borrow
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xCB | 2 | 2 | Immediate | None |
    pub fn sbx(&mut self, mode: &AddressingMode) {
        todo!("sbx");
    }

    /// # DCP
    ///
    /// Equivalent to DEC value then CMP value, except supporting more addressing modes. LDA #$FF followed by DCP can be used to check if the decrement underflows, which is useful for multi-byte decrements.
    ///
    /// [JA]
    /// DEC命令の後にCMP命令を実行することと同等だが、より多くのアドレッシングモードをサポートする。LDA #$FFを実行した後にDCPを使用することで、デクリメント（減算）の結果としてアンダーフローが発生したかどうかを確認でき、マルチバイトの減算処理に役立つ。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set if A >= value
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xC7 | 2 | 5 | ZeroPage | None |
    /// | 0xD7 | 2 | 6 | ZeroPage_X | None |
    /// | 0xCF | 3 | 6 | Absolute | None |
    /// | 0xDF | 3 | 7 | Absolute_X | None |
    /// | 0xDB | 3 | 7 | Absolute_Y | None |
    /// | 0xC3 | 2 | 8 | Indirect_X | None |
    /// | 0xD3 | 2 | 8 | Indirect_Y | None |
    pub fn dcp(&mut self, mode: &AddressingMode) {
        self.dec(mode);
        self.cmp(mode);
    }

    /// # ISB
    ///
    /// Equivalent to INC value then SBC value.
    ///
    /// [JA]
    /// メモリを INC した後に SBC を行うのと同等。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set if no borrow
    /// - **Overflow Flag**: Set if sign bit is incorrect
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xE7 | 2 | 5 | ZeroPage | None |
    /// | 0xF7 | 2 | 6 | ZeroPage_X | None |
    /// | 0xEF | 3 | 6 | Absolute | None |
    /// | 0xFF | 3 | 7 | Absolute_X | None |
    /// | 0xFB | 3 | 7 | Absolute_Y | None |
    /// | 0xE3 | 2 | 8 | Indirect_X | None |
    /// | 0xF3 | 2 | 8 | Indirect_Y | None |
    pub fn isb(&mut self, mode: &AddressingMode) {
        self.inc(mode);
        self.sbc(mode);
    }

    /// # JAM
    ///
    /// Stop program counter (processor lock up).
    ///
    /// [JA]
    /// プログラムカウンタを停止します（プロセッサロックアップ）。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x02 | 1 | 0 | Implied | None |
    /// | 0x12 | 1 | 0 | Implied | None |
    /// | 0x22 | 1 | 0 | Implied | None |
    /// | 0x32 | 1 | 0 | Implied | None |
    /// | 0x42 | 1 | 0 | Implied | None |
    /// | 0x52 | 1 | 0 | Implied | None |
    /// | 0x62 | 1 | 0 | Implied | None |
    /// | 0x72 | 1 | 0 | Implied | None |
    /// | 0x92 | 1 | 0 | Implied | None |
    /// | 0xB2 | 1 | 0 | Implied | None |
    /// | 0xD2 | 1 | 0 | Implied | None |
    /// | 0xF2 | 1 | 0 | Implied | None |
    pub fn jam(&mut self, mode: &AddressingMode) {
        todo!("jam");
    }

    /// # LAE
    ///
    /// AND memory with stack pointer, transfer result to accu-mulator, X register and stack pointer.
    ///
    /// [JA]
    /// メモリとスタックポインタでANDを取り、結果をアキュムレータ、Xレジスタ、スタックポインタへ転送します。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Undocumented
    /// - **Zero Flag**: Undocumented
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xBB | 3 | 4 | Absolute_Y | Page |
    pub fn lae(&mut self, mode: &AddressingMode) {
        todo!("lae");
    }

    /// # LAX
    ///
    /// Load accumulator and X register with memory(Shortcut for LDA value then TAX).
    ///
    /// [JA]
    /// アキュムレータおよびXレジスタにメモリの値をロードする(LDA の後に TAX を行うのと同等)。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0xA7 | 2 | 3 | ZeroPage | None |
    /// | 0xB7 | 2 | 4 | ZeroPage_Y | None |
    /// | 0xAF | 3 | 4 | Absolute | None |
    /// | 0xBF | 3 | 4 | Absolute_Y | Page |
    /// | 0xA3 | 2 | 6 | Indirect_X | None |
    /// | 0xB3 | 2 | 5 | Indirect_Y | Page |
    pub fn lax(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        let operand = self.mem_read(addr);
        self.register_a = operand;
        self.register_x = operand;
        self.update_zero_and_negative_flags(operand);
    }

    /// # RLA
    ///
    /// Equivalent to ROL value then AND value.
    ///
    /// [JA]
    /// メモリを ROL した後に AND を行うのと同等。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set to bit 7 of original value
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x27 | 2 | 5 | ZeroPage | None |
    /// | 0x37 | 2 | 6 | ZeroPage_X | None |
    /// | 0x2F | 3 | 6 | Absolute | None |
    /// | 0x3F | 3 | 7 | Absolute_X | None |
    /// | 0x3B | 3 | 7 | Absolute_Y | None |
    /// | 0x23 | 2 | 8 | Indirect_X | None |
    /// | 0x33 | 2 | 8 | Indirect_Y | None |
    pub fn rla(&mut self, mode: &AddressingMode) {
        self.rol(mode);
        self.and(mode);
    }

    /// # RRA
    ///
    /// Equivalent to ROR value then ADC value.
    ///
    /// [JA]
    /// メモリを ROR した後に ADC を行うのと同等。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set if overflow in bit 7
    /// - **Overflow Flag**: Set if sign bit is incorrect
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x67 | 2 | 5 | ZeroPage | None |
    /// | 0x77 | 2 | 6 | ZeroPage_X | None |
    /// | 0x6F | 3 | 6 | Absolute | None |
    /// | 0x7F | 3 | 7 | Absolute_X | None |
    /// | 0x7B | 3 | 7 | Absolute_Y | None |
    /// | 0x63 | 2 | 8 | Indirect_X | None |
    /// | 0x73 | 2 | 8 | Indirect_Y | None |
    pub fn rra(&mut self, mode: &AddressingMode) {
        self.ror(mode);
        self.adc(mode);
    }

    /// # SLO
    ///
    /// Equivalent to ASL value then ORA value.
    ///
    /// [JA]
    /// メモリを ASL した後に ORA を行うのと同等。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set to bit 7 of original value
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x07 | 2 | 5 | ZeroPage | None |
    /// | 0x17 | 2 | 6 | ZeroPage_X | None |
    /// | 0x0F | 3 | 6 | Absolute | None |
    /// | 0x1F | 3 | 7 | Absolute_X | None |
    /// | 0x1B | 3 | 7 | Absolute_Y | None |
    /// | 0x03 | 2 | 8 | Indirect_X | None |
    /// | 0x13 | 2 | 8 | Indirect_Y | None |
    pub fn slo(&mut self, mode: &AddressingMode) {
        self.asl(mode);
        self.ora(mode);
    }

    /// # SRE
    ///
    /// Equivalent to LSR value then EOR value.
    ///
    /// [JA]
    /// メモリを LSR した後に EOR を行うのと同等。
    ///
    /// ## Affected Flags
    /// - **Negative Flag**: Set if result bit7 set
    /// - **Zero Flag**: Set if result is zero
    /// - **Carry Flag**: Set to bit 0 of original value
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x47 | 2 | 5 | ZeroPage | None |
    /// | 0x57 | 2 | 6 | ZeroPage_X | None |
    /// | 0x4F | 3 | 6 | Absolute | None |
    /// | 0x5F | 3 | 7 | Absolute_X | None |
    /// | 0x5B | 3 | 7 | Absolute_Y | None |
    /// | 0x43 | 2 | 8 | Indirect_X | None |
    /// | 0x53 | 2 | 8 | Indirect_Y | None |
    pub fn sre(&mut self, mode: &AddressingMode) {
        self.lsr(mode);
        self.eor(mode);
    }

    /// # SHX
    ///
    /// Incorrectly-implemented version of STX a,Y. Data written is ANDed with (high byte of literal address + 1).
    ///
    /// [JA]
    /// STX a,Y の誤実装版。書き込む値は (リテラルアドレス上位バイト+1) とのANDが取られる。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x9E | 3 | 5 | Absolute_Y | None |
    pub fn shx(&mut self, mode: &AddressingMode) {
        todo!("shx");
    }

    /// # SHY
    ///
    /// Incorrectly-implemented version of STY a,X. Data written is ANDed with (high byte of literal address + 1).
    ///
    /// [JA]
    /// STY a,X の誤実装版。書き込む値は (リテラルアドレス上位バイト+1) とのANDが取られる。
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x9C | 3 | 5 | Absolute_X | None |
    pub fn shy(&mut self, mode: &AddressingMode) {
        todo!("shy");
    }

    /// # ANE
    ///
    /// Exact operation unknown.
    /// Read the referenced documents for more information and observations.
    /// Addressing  |Mnemonics  |Opc|Sz | n
    ///
    /// [JA]
    /// 正確な動作は不明です。
    /// 詳細な情報と観察結果は参照ドキュメントを確認してください。
    /// Addressing | Mnemonics | Opc | Sz | n
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x8B | 2 | 2 | Immediate | None |
    pub fn ane(&mut self, mode: &AddressingMode) {
        todo!("ane");
    }

    /// # SHS
    ///
    /// AND X register with accumulator and store result in stack pointer, then AND stack pointer with the high byte of the target address of the argument + 1.
    /// Store result in memory.
    /// S =3D X AND A, M =3D S AND HIGH(arg) + 1
    ///
    /// [JA]
    /// XレジスタとアキュムレータでANDを取り結果をスタックポインタへ格納し、その後スタックポインタと対象アドレス上位バイト+1をANDします。
    /// 結果をメモリへ格納します。
    /// S = X AND A, M = S AND HIGH(arg) + 1
    ///
    /// ## Instruction Information
    /// | Opcode | Bytes | Cycles | Addressing Mode | Cycle Calc Mode |
    /// | --- | --- | --- | --- | --- |
    /// | 0x9B | 3 | 5 | Absolute_Y | None |
    pub fn shs(&mut self, mode: &AddressingMode) {
        todo!("shs");
    }
}
