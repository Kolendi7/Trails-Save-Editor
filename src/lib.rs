//! Library of the five save editors: calvard (Daybreak, Daybreak II, Horizon saves), crossbell (Zero / Azure saves), liberl (Sky 1st / 2nd saves), erebonia (Cold Steel I–IV and Reverie saves), nayuta (Boundless Trails saves), growth (stats and EXP by level), backup (backup copies), pack (the encrypted data.dat), crash (crash report). The programs themselves are the *_save_main.rs files; the format of the saves is described in docs/SAVE_FORMAT.md.
//!
//! Библиотека пяти редакторов сохранений: calvard (сохранения Daybreak, Daybreak II, Horizon), crossbell (сохранения Zero / Azure), liberl (сохранения Sky 1st / 2nd), erebonia (сохранения Cold Steel I–IV и Reverie), nayuta (сохранения Boundless Trails), growth (параметры и опыт по уровню), backup (резервные копии), pack (зашифрованный data.dat), crash (отчёт о падении). Сами программы — файлы *_save_main.rs; устройство сохранений описано в docs/SAVE_FORMAT_RU.md.

pub mod backup;
pub mod calvard;
pub mod crash;
pub mod crossbell;
pub mod erebonia;
pub mod growth;
pub mod liberl;
pub mod nayuta;
pub mod pack;
