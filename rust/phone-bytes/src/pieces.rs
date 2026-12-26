//! What the generated code needs and what isn't generated: single values, and the ways to write lists.

use std::net::IpAddr;

use phone_core::phone_join::RandomBytes;
use phone_flat as flat;
use phone_flat::flatbuffers::{FlatBufferBuilder, ForwardsUOffset, Vector, WIPOffset};

use crate::up::Malformed;

/// Where everything is written to.
pub(crate) type To<'a> = FlatBufferBuilder<'a, flat::Memory>;

/// A list of things that lie apart, each written by `write`.
pub(crate) fn vector<'a, From, T>(
    to: &mut To<'a>,
    items: impl Iterator<Item = From>,
    write: impl Fn(&mut To<'a>, From) -> WIPOffset<T>,
) -> WIPOffset<Vector<'a, ForwardsUOffset<T>>> {
    let items: Vec<_> = items.map(|item| write(to, item)).collect();
    to.create_vector(&items)
}

/// Bytes as an item of a list.
pub(crate) fn blob<'a>(to: &mut To<'a>, bytes: &[u8]) -> WIPOffset<flat::Blob<'a>> {
    let bytes = Some(to.create_vector(bytes));
    flat::Blob::create(to, &flat::BlobArgs { bytes })
}

/// Red, green and blue in one number, as Kotlin's `Rgb` has them.
pub(crate) fn rgb([red, green, blue]: &[u8; 3]) -> u32 {
    u32::from_be_bytes([0, *red, *green, *blue])
}

/// Four bytes or sixteen.
pub(crate) fn ip_bytes(address: &IpAddr) -> Vec<u8> {
    match address {
        IpAddr::V4(address) => address.octets().into(),
        IpAddr::V6(address) => address.octets().into(),
    }
}

pub(crate) fn ip(bytes: &[u8]) -> Result<IpAddr, Malformed> {
    if let Ok(four) = <[u8; 4]>::try_from(bytes) {
        return Ok(four.into());
    }
    <[u8; 16]>::try_from(bytes)
        .map(Into::into)
        .map_err(|_| Malformed)
}

pub(crate) fn json(text: &str) -> Result<phone_wire::Json, Malformed> {
    let raw = serde_json::value::RawValue::from_string(text.to_owned());
    raw.map(Into::into).map_err(|_| Malformed)
}

/// Random bytes from the system, for a way to sign in that needs them. So no screen has to know what good ones are.
pub(crate) fn fresh_random_bytes() -> Result<RandomBytes, Malformed> {
    use std::io::Read as _;
    let mut bytes = [0; 32];
    (std::fs::File::open("/dev/urandom"))
        .and_then(|mut system| system.read_exact(&mut bytes))
        .map_err(|_| Malformed)?;
    Ok(RandomBytes::new(bytes))
}
