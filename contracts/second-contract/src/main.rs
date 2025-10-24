#![cfg_attr(not(any(feature = "library", test)), no_std)]
#![cfg_attr(not(test), no_main)]

use ckb_std::{
    ckb_constants::Source,
    error::SysError,
    syscalls::{
        self,
        pipe,
        spawn,
        SpawnArgs,
        wait,
    },
};
use ckb_std::debug;
#[cfg(any(feature = "library", test))]
extern crate alloc;
use alloc::vec::Vec;
#[cfg(not(any(feature = "library", test)))]
ckb_std::entry!(program_entry);
#[cfg(not(any(feature = "library", test)))]
// By default, the following heap configuration is used:
// * 16KB fixed heap
// * 1.2MB(rounded up to be 16-byte aligned) dynamic heap
// * Minimal memory block in dynamic heap is 64 bytes
// For more details, please refer to ckb-std's default_alloc macro
// and the buddy-alloc alloc implementation.
ckb_std::default_alloc!(16384, 1258306, 64);

pub fn program_entry() -> i8 {
    debug!("This is a sample contract!");
    let fds = pipe().unwrap();
    let sth = &[fds.1];
    
    // create a default value for  pub argv: *const *const i8,
    let argv: *const *const i8 = core::ptr::null();
    //create pointer of type  *mut u64 to hold process id
    let mut process_id: u64 = 0;
    
    let mut spwn_args = SpawnArgs{
        argc: 1,
        argv: argv,
        process_id: &mut process_id as *mut u64,
        inherited_fds: sth as *const u64,
    };
    let input_cell_index = 1 as usize;
    let pid = spawn(input_cell_index, Source::CellDep, 0 as usize, 0 as usize, &mut spwn_args);
    wait(pid.unwrap()).unwrap();
    0
}