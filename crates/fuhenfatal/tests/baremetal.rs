// SPDX-License-Identifier: Apache-2.0
//! The facade's public contract, running **on bare metal** with no allocator, no OS and
//! no standard library.
//!
//! Why a harness and not the ordinary test target: a bare-metal binary has no
//! process to run libtest in, so this target declares `harness = false` in the
//! manifest and reports its own count in the same one-line shape libtest uses.
//! The runner in `gateplan/baremetal/` is what turns that line into a gateable
//! exit status, and a binary that prints nothing fails the job on purpose.
//!
//! What it proves: the contract's data map and its `-> !` dispatch type-check
//! hold on the target itself, with the compiler and the CPU of that target.
//! What it does not prove: that anything stops the process — this crate has no
//! trap to run. The run ends parked in a low-power loop and the runner ends it
//! once the count has been printed and read.
//!
//! The mutation of the counters is local state, never a `static mut` and never
//! an atomic: the harness is single-threaded and interrupt-free, which is the
//! whole reason the counters need no synchronisation at all.

// The base mode is honest and unconditional: this harness is `no_std` on every
// target, and the hosted build is an inert stub — a C `main` the host's runtime
// finds — with nothing from `std` in it. The bare-metal run is selected by the
// target, not by a feature, exactly like the trap of the backend crate.
#![no_std]
#![cfg_attr(target_os = "none", no_main)]

// `std` is reached only in the hosted build of this file, which is where it
// legitimately lives: the hosted test binary needs the runtime to link, and
// the bare-metal build has no use for it. With `harness = false` Cargo builds a
// program, not a libtest target, so `cfg(test)` must not be the hosted gate.
#[cfg(not(target_os = "none"))]
extern crate std;

#[cfg(not(target_os = "none"))]
fn main() {}

#[cfg(target_os = "none")]
mod bare {
    use core::panic::PanicInfo;

    /// The count this run reports. Local to the call chain, by design.
    struct Counters {
        cases: u32,
        failed: u32,
    }

    impl Counters {
        fn new() -> Self {
            Self {
                cases: 0,
                failed: 0,
            }
        }

        /// Records one case: what ran, whether it held, and the name a reader
        /// needs to find it again.
        fn check(&mut self, name: &str, ok: bool) {
            self.cases += 1;
            if ok {
                return;
            }
            self.failed += 1;
            puts("fail: ");
            puts(name);
            putc(b'\n');
        }

        /// The libtest-shaped line the runner reads, with the count that really
        /// ran: no count is ever written that the run did not produce.
        fn report(&self) {
            let passed = self.cases - self.failed;
            put_u32_str("\ntest result: ");
            if self.failed == 0 {
                puts("ok. ");
            } else {
                puts("FAILED. ");
            }
            put_u32(passed);
            puts(" passed; ");
            put_u32(self.failed);
            puts(" failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n");
        }
    }

    /// Puts one byte where this machine can read it.
    #[cfg(all(target_arch = "arm", target_os = "none"))]
    fn putc(c: u8) {
        // SAFETY: the semihosting call is a `bkpt 0xab` sequence the emulator
        // intercepts: the operation number sits in r0 and the pointer to the
        // single byte in r1, and it returns to the next instruction. It writes
        // one byte of this harness's own buffer; it touches nothing else.
        unsafe {
            core::arch::asm!(
                "bkpt #0xab",
                in("r0") 3u32,
                in("r1") &c as *const u8 as u32,
                options(nostack, preserves_flags)
            );
        }
    }

    #[cfg(target_arch = "aarch64")]
    fn putc(c: u8) {
        // SAFETY: the PL011 UART of the virt machine answers writes to its data
        // register at 0x0900_0000; one byte written there reaches the console.
        unsafe { core::ptr::write_volatile(0x0900_0000 as *mut u32, c as u32) }
    }

    #[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
    fn putc(c: u8) {
        // SAFETY: the ns16550-compatible UART of the virt machine has its
        // transmit holding register at 0x1000_0000; one byte written there
        // reaches the console.
        unsafe { core::ptr::write_volatile(0x1000_0000 as *mut u8, c) }
    }

    /// A target whose console route this workspace has not validated: the harness
    /// compiles, and a run there reports nothing — which the runner rejects. No
    /// runtime is claimed for those targets, and the register says so.
    #[cfg(not(any(
        all(target_arch = "arm", target_os = "none"),
        target_arch = "aarch64",
        any(target_arch = "riscv32", target_arch = "riscv64")
    )))]
    fn putc(_c: u8) {}

    fn puts(s: &str) {
        for byte in s.bytes() {
            putc(byte);
        }
    }

    /// Prints an unsigned decimal, so the count line carries a real number and
    /// not a placeholder.
    fn put_u32(mut value: u32) {
        let mut digits = [0u8; 10];
        let mut used = 0;
        if value == 0 {
            putc(b'0');
            return;
        }
        while value > 0 {
            digits[used] = b'0' + (value % 10) as u8;
            used += 1;
            value /= 10;
        }
        while used > 0 {
            used -= 1;
            putc(digits[used]);
        }
    }

    fn put_u32_str(s: &str) {
        puts(s);
    }

    /// The panic handler the target needs: says what happened, then parks.
    /// A panic is never silent and never swallowed.
    #[panic_handler]
    fn on_panic(info: &PanicInfo) -> ! {
        puts("fail: panic ");
        if let Some(location) = info.location() {
            puts(location.file());
            putc(b':');
            put_u32(location.line());
        }
        putc(b'\n');
        park()
    }

    /// Ends the run without a trap: this crate has no stop instruction of its
    /// own, and inventing one here would put asm into the contract crate.
    fn park() -> ! {
        puts("harness: mode=halt\n");
        loop {
            #[cfg(target_arch = "arm")]
            // SAFETY: `wfi` only parks the core until the next event; it reads
            // and writes no memory and changes no register the caller keeps.
            unsafe {
                core::arch::asm!("wfi", options(nomem, nostack, preserves_flags))
            };
            #[cfg(not(target_arch = "arm"))]
            core::hint::spin_loop();
        }
    }

    /// A backend the dispatch can be proved against without ever being called:
    /// on bare metal there is no unwinding to catch, so the case is the type
    /// check, stated as such in the count line.
    struct NeverCalledAbort;

    impl fuhenfatal::Abort for NeverCalledAbort {
        fn abort(_reason: fuhenfatal::AbortReason) -> ! {
            park()
        }
    }

    fn dispatch_typechecks() {
        fn takes_backend<A: fuhenfatal::Abort>(_: A) {}
        takes_backend(NeverCalledAbort);
    }

    /// Where a fault vector parks: an exception must never run data, and a run
    /// that reaches one has to hang visibly rather than limp on.
    #[cfg(all(target_arch = "arm", target_os = "none"))]
    #[unsafe(no_mangle)]
    pub extern "C" fn hang() -> ! {
        park()
    }

    /// The Cortex-M vector table: the core reads the initial stack pointer from
    /// word 0 and the reset PC from word 1 before any instruction of this file
    /// runs, so the table must sit at address zero — the linker script keeps it
    /// exactly there. The stack tops are board facts of the machines QEMU models
    /// for these targets, measured on this host and written down here. The
    /// fields carry the symbols themselves rather than their addresses cast to
    /// integers: a pointer has no integer value in a constant, and asking for
    /// one is a compile error rather than a relocation.
    #[cfg(all(target_arch = "arm", target_os = "none"))]
    #[repr(C)]
    pub struct VectorTable {
        initial_sp: usize,
        reset: extern "C" fn() -> !,
        handlers: [extern "C" fn() -> !; 14],
    }

    #[cfg(all(target_arch = "arm", target_os = "none"))]
    #[unsafe(link_section = ".vector_table")]
    #[unsafe(no_mangle)]
    pub static VECTOR_TABLE: VectorTable = {
        // The stack top is a board fact, not a target fact: the microbit keeps
        // its RAM at 0x2000_0000 and the MPS2 boards keep theirs at 0x0000_0000.
        // The sweep plan names the board with a `--cfg` in the target's own
        // RUSTFLAGS, which is portable and per-target, so no machine path and no
        // fragile runtime detection is involved.
        const STACK_TOP: usize = if cfg!(board_microbit) {
            0x2000_4000
        } else if cfg!(target_abi = "eabi") && !cfg!(target_feature = "v6m") {
            0x2000_4000
        } else {
            0x0040_0000
        };
        VectorTable {
            initial_sp: STACK_TOP,
            reset: _start,
            handlers: [hang; 14],
        }
    };

    /// The entry point QEMU enters at, naked so the stack is set before any
    /// prologue stores to it. The machines this workspace measures enter at the
    /// load base of the ELF, so it sits in `.text.start`, first in the image.
    #[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
    #[unsafe(naked)]
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".text.start")]
    pub extern "C" fn _start() -> ! {
        // SAFETY: a naked function holds this assembler and nothing else; it
        // sets the stack pointer to the top the linker script reserves and
        // tail-calls the body without returning.
        core::arch::naked_asm!(
            "la sp, __stack_top",
            "j {body}",
            body = sym bare_metal_start,
        );
    }

    /// The AArch64 entry, same shape: the stack first, then the body.
    #[cfg(target_arch = "aarch64")]
    #[unsafe(naked)]
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".text.start")]
    pub extern "C" fn _start() -> ! {
        // SAFETY: a naked function holds this assembler and nothing else; it
        // sets the stack pointer to the top the linker script reserves and
        // branches to the body without returning.
        core::arch::naked_asm!(
            "adrp x0, __stack_top",
            "add x0, x0, :lo12:__stack_top",
            "mov sp, x0",
            "b {body}",
            body = sym bare_metal_start,
        );
    }

    /// On Cortex-M the vector table itself carries the initial stack pointer
    /// and the reset PC, so the entry needs no assembler of its own.
    #[cfg(all(target_arch = "arm", target_os = "none"))]
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".text.start")]
    pub extern "C" fn _start() -> ! {
        bare_metal_start()
    }

    /// The body of the run. The machine's entry point is `_start` above: on
    /// Cortex-M the vector table hands it the stack and the PC, and everywhere
    /// else `_start` sets the stack pointer first, because the emulator enters
    /// this image with the stack register unset and the prologue of any Rust
    /// function stores to it before the first line of this body runs.
    fn bare_metal_start() -> ! {
        let mut counters = Counters::new();
        puts("harness: mode=halt\n");

        counters.check(
            "the thousand-wide blocks are the reserved map",
            fuhenfatal::blocks::CORE == 0
                && fuhenfatal::blocks::ALLOC == 1000
                && fuhenfatal::blocks::BUS == 2000
                && fuhenfatal::blocks::EXEC == 3000
                && fuhenfatal::blocks::UNASSIGNED == 9000,
        );

        counters.check(
            "the known reasons carry the codes the map declares",
            fuhenfatal::AbortReason::Unspecified.code() == fuhenfatal::blocks::CORE
                && fuhenfatal::AbortReason::AllocPoolExhausted.code() == fuhenfatal::blocks::ALLOC
                && fuhenfatal::AbortReason::AllocCorruptHeader.code()
                    == fuhenfatal::blocks::ALLOC + 1,
        );

        counters.check("the code is a compile-time constant", {
            const UNSPECIFIED: u32 = fuhenfatal::AbortReason::Unspecified.code();
            UNSPECIFIED == 0
        });

        // The dispatch to the named backend is a compile-time fact: the
        // trait conformance and the `abort_with::<A>` instantiation are judged by
        // the compiler, and no runtime value can observe a dispatch that stops
        // the process, so the check that answered a literal `true` is retired.
        // The type-level signal stays and is still called here.
        dispatch_typechecks();
        let _shim = fuhenfatal::abort_with::<NeverCalledAbort>;

        counters.report();
        park()
    }
}
