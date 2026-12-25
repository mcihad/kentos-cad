//! What the program's start and files rest on, and nothing more: the command line that starts it ([`args`]), the recent
//! files it keeps ([`recent`]), where an installation keeps what it reads ([`install`]) and where the program keeps what
//! it writes for the user ([`folders`]).

pub mod args;
pub mod folders;
pub mod install;
pub mod recent;
