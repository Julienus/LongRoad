//! Le coeur du jeu, sans aucun affichage : terrain, physique, charrette, récit.
//! On peut donc simuler un voyage entier en quelques secondes (voir `tests/voyage.rs`).
pub mod monde;
pub mod recit;
pub mod terrain;
pub use rapier3d::math::{Pose, Rotation, Vector};
