//! AD-agnostic tensor computation graph engine.

pub mod compile;
mod eval;
pub mod graph;
pub mod materialize;
pub mod resolve;
pub mod traits;
pub mod types;

pub use traits::{EvaluableGraphOperation, GraphOperation};
pub use types::{LocalValueId, OperationKey, OperationRole, ValueKey, ValueRef};
