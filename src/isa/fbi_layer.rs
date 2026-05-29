use hace_fem_fan_fbi::{Fbi32, Fbi64};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedFbiAddress {
    pub type_id: u8,
    pub partner_id: u16,
    pub module_id: u8,
    pub feature_id: u8,
    pub variant_id: u8,
    pub version_id: u8,
}

#[inline]
pub fn encode_fbi32(type_id: u8, partner: u16, module: u8, feature: u8) -> Fbi32 {
    Fbi32::new(type_id, partner, module, feature)
}

#[inline]
pub fn encode_fbi64(
    type_id: u8,
    partner: u16,
    module: u8,
    feature: u8,
    variant: u8,
    version: u8,
) -> Fbi64 {
    Fbi64::from_parts(type_id, partner, module, feature, variant, version)
}

#[inline]
pub fn decode_fbi64(id: Fbi64) -> Option<DecodedFbiAddress> {
    if !id.is_checksum_valid() {
        return None;
    }

    Some(DecodedFbiAddress {
        type_id: id.type_id(),
        partner_id: id.partner_id(),
        module_id: id.module_id(),
        feature_id: id.feature_id(),
        variant_id: id.variant_id(),
        version_id: id.version_id(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fbi64_roundtrip_decode() {
        let id = encode_fbi64(0x4, 0x001, 0x01, 0x02, 0x00, 0x01);
        let decoded = decode_fbi64(id).expect("checksum valid");
        assert_eq!(decoded.type_id, 0x4);
        assert_eq!(decoded.partner_id, 0x001);
        assert_eq!(decoded.module_id, 0x01);
        assert_eq!(decoded.feature_id, 0x02);
    }
}
