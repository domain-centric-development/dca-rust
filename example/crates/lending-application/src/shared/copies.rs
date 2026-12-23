use dca_building_blocks::hexagonal::port_out::Repository;
use lending_domain::copy::LendableCopy;

/// The copies lending knows.
pub trait LendableCopyRepository: Repository<LendableCopy> {}
