/*!
![stem][stem_logo.svg]

[`Wire`]: crate::wire::Wire
[`RoundWire`]: crate::round::RoundWire
[`RectangularWire`]: crate::rectangular::RectangularWire
[`StrandedWire`]: crate::stranded::StrandedWire
[`SffWire`]: crate::sff::SffWire
[`CastWire`]: crate::cast::CastWire
[`resistance`]: crate::resistance

Wire definition for stem – a Simulation Toolbox for Electric Machines. The
[stem book](https://stefanmathis.github.io/stem_book/) provides a comprehensive
guide to the framework, while this crate's documentation describes its API.

 */
#![cfg_attr(feature = "doc-images",
    doc = ::embed_doc_image::embed_image!("stem_logo.svg", "docs/img/stem_logo.svg")
)]
#![cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
#![doc = include_str!("../docs/main.md")]
#![deny(missing_docs)]

pub mod error;
pub mod resistance;
pub mod wire;

pub mod cast;
pub mod rectangular;
pub mod round;
pub mod sff;
pub mod stranded;
pub use stem_material;

pub mod prelude {
    /*!
    This module reexports all wire types defined in stem_wire, the
    [`Wire`] trait as well as the
    [`stem_material::prelude`](https://docs.rs/stem_material/latest/stem_material/prelude/index.html)
    module to simplify the usage of this crate.
     */

    pub use crate::cast::CastWire;
    pub use crate::rectangular::RectangularWire;
    pub use crate::round::RoundWire;
    pub use crate::sff::SffWire;
    pub use crate::stranded::{StrandedWire, WireGroup};
    pub use crate::wire::Wire;
    pub use stem_material;

    #[doc(hidden)]
    pub use stem_material::prelude::*;

    #[doc(hidden)]
    pub use stem_material::var_quantity;
}
