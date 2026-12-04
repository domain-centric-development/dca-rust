use dca_building_blocks::ddd::tactical::*;

/// A value that carries a persistence derive.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Thing(u32);
impl Value for Thing {}
