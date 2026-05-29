use rr_infra_hbi::RuntimeKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HbiPolicyEnvelope {
    pub runtime_hint: RuntimeKind,
    pub authority_level: u8,
}
