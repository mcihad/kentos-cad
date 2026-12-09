//! The kcdb crate's integration tests as one binary (as the project file codec's): the round trip over every valid
//! project file fixture, the format's own fixtures (the independent writer's files), a database another program
//! changed (its own tables, extensions, triggers) and the refusals.

mod broken;
mod fixtures;
mod rewrite;
mod roundtrip;
mod util;
