use serde::Serialize;
use utoipa::ToSchema;

pub const SPONSORSHIP_FORMULA_VERSION: &str = "sponsorship-value-v1";

#[derive(Clone, Copy, Debug)]
pub struct SponsorshipSignals {
    pub quality_score: f64,
    pub retention: f64,
    pub repeat_listener_rate: f64,
    pub unique_verified_listeners: u64,
    pub moderation_penalty: f64,
    pub fraud_penalty: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct SponsorshipComponents {
    pub base_cpm_minor: i64,
    pub quality_premium_minor: i64,
    pub attention_premium_minor: i64,
    pub loyalty_premium_minor: i64,
    pub scale_premium_minor: i64,
    pub trust_penalty_minor: i64,
    pub estimated_cpm_minor: i64,
}

pub fn sponsorship_value_v1(signals: SponsorshipSignals) -> SponsorshipComponents {
    let quality = sanitize_signal(signals.quality_score);
    let retention = sanitize_signal(signals.retention);
    let repeat_listener_rate = sanitize_signal(signals.repeat_listener_rate);
    let moderation_penalty = sanitize_signal(signals.moderation_penalty);
    let fraud_penalty = sanitize_signal(signals.fraud_penalty);

    let base_cpm_minor = 800;
    let quality_premium_minor = (quality * 2_000.0).round() as i64;
    let attention_premium_minor = (retention * 1_000.0).round() as i64;
    let loyalty_premium_minor = (repeat_listener_rate * 1_200.0).round() as i64;
    let scale =
        ((signals.unique_verified_listeners as f64 + 1.0).ln() / 1001.0_f64.ln()).clamp(0.0, 1.0);
    let scale_premium_minor = (scale * 1_000.0).round() as i64;
    let trust_penalty_minor =
        (((moderation_penalty + fraud_penalty) / 0.75).clamp(0.0, 1.0) * 2_000.0).round() as i64;
    let estimated_cpm_minor = (base_cpm_minor
        + quality_premium_minor
        + attention_premium_minor
        + loyalty_premium_minor
        + scale_premium_minor
        - trust_penalty_minor)
        .clamp(400, 6_000);

    SponsorshipComponents {
        base_cpm_minor,
        quality_premium_minor,
        attention_premium_minor,
        loyalty_premium_minor,
        scale_premium_minor,
        trust_penalty_minor,
        estimated_cpm_minor,
    }
}

fn sanitize_signal(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_signals() -> SponsorshipSignals {
        SponsorshipSignals {
            quality_score: 0.0,
            retention: 0.0,
            repeat_listener_rate: 0.0,
            unique_verified_listeners: 0,
            moderation_penalty: 0.0,
            fraud_penalty: 0.0,
        }
    }

    #[test]
    fn deterministic() {
        let signals = SponsorshipSignals {
            quality_score: 0.73,
            retention: 0.64,
            repeat_listener_rate: 0.41,
            unique_verified_listeners: 237,
            moderation_penalty: 0.08,
            fraud_penalty: 0.03,
        };
        assert_eq!(sponsorship_value_v1(signals), sponsorship_value_v1(signals));
    }

    #[test]
    fn zero_signals_return_base_cpm() {
        assert_eq!(
            sponsorship_value_v1(zero_signals()),
            SponsorshipComponents {
                base_cpm_minor: 800,
                quality_premium_minor: 0,
                attention_premium_minor: 0,
                loyalty_premium_minor: 0,
                scale_premium_minor: 0,
                trust_penalty_minor: 0,
                estimated_cpm_minor: 800,
            }
        );
    }

    #[test]
    fn output_is_bounded_at_both_extremes() {
        let mut signals = zero_signals();
        signals.quality_score = 10.0;
        signals.retention = 10.0;
        signals.repeat_listener_rate = 10.0;
        signals.unique_verified_listeners = u64::MAX;
        assert_eq!(sponsorship_value_v1(signals).estimated_cpm_minor, 6_000);

        signals.quality_score = 0.0;
        signals.retention = 0.0;
        signals.repeat_listener_rate = 0.0;
        signals.unique_verified_listeners = 0;
        signals.moderation_penalty = 1.0;
        signals.fraud_penalty = 1.0;
        assert_eq!(sponsorship_value_v1(signals).estimated_cpm_minor, 400);
    }

    #[test]
    fn attention_loyalty_and_scale_increase_estimate() {
        let base = sponsorship_value_v1(zero_signals()).estimated_cpm_minor;
        let mut signals = zero_signals();
        signals.retention = 0.5;
        assert!(sponsorship_value_v1(signals).estimated_cpm_minor > base);

        signals = zero_signals();
        signals.repeat_listener_rate = 0.5;
        assert!(sponsorship_value_v1(signals).estimated_cpm_minor > base);

        signals = zero_signals();
        signals.unique_verified_listeners = 100;
        assert!(sponsorship_value_v1(signals).estimated_cpm_minor > base);
    }

    #[test]
    fn trust_penalties_reduce_estimate() {
        let mut signals = zero_signals();
        signals.quality_score = 0.5;
        let trusted = sponsorship_value_v1(signals).estimated_cpm_minor;
        signals.moderation_penalty = 0.2;
        signals.fraud_penalty = 0.1;
        assert!(sponsorship_value_v1(signals).estimated_cpm_minor < trusted);
    }

    #[test]
    fn nonfinite_signals_are_safe() {
        let mut signals = zero_signals();
        signals.quality_score = f64::NAN;
        signals.retention = f64::INFINITY;
        signals.repeat_listener_rate = f64::NEG_INFINITY;
        signals.moderation_penalty = f64::NAN;
        signals.fraud_penalty = f64::INFINITY;
        assert_eq!(
            sponsorship_value_v1(signals),
            sponsorship_value_v1(zero_signals())
        );
    }
}
