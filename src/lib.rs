//! Library of the three save editors: calvard (Daybreak, Daybreak II, Horizon saves), crossbell (Zero / Azure saves), liberl (Sky 1st / 2nd saves), pack (the encrypted data.dat), crash (crash report). The programs themselves are calvard_save_main.rs, crossbell_save_main.rs and liberl_save_main.rs; the format of the saves is described in docs/SAVE_FORMAT.md.
//!
//! Библиотека трёх редакторов сохранений: calvard (сохранения Daybreak, Daybreak II, Horizon), crossbell (сохранения Zero / Azure), liberl (сохранения Sky 1st / 2nd), pack (зашифрованный data.dat), crash (отчёт о падении). Сами программы — calvard_save_main.rs, crossbell_save_main.rs и liberl_save_main.rs; устройство сохранений описано в docs/SAVE_FORMAT_RU.md.

pub mod calvard;
pub mod crash;
pub mod crossbell;
pub mod liberl;
pub mod pack;
