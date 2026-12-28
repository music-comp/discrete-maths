//! Discrete mathematics for music and other cyclic structures.
//!
//! The same circle can describe pitch classes or rhythmic pulses. The
//! [`cyclic`] module measures gaps, translates coordinates with signed carry,
//! and reconstructs a traversal without
//! imposing a musical interpretation.

pub mod cyclic;

pub mod sequence;

pub mod ratio;

pub mod finite;

pub mod group;

pub mod fibre;

pub mod traversal;

pub mod graph;

pub mod optimisation;

pub mod geometry;

pub mod choice;

pub mod transport;

pub mod logarithmic;
