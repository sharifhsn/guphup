use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug)]
pub struct QualitySignals {
    pub rating_sum: f64,
    pub rating_count: u32,
    pub retention: f64,
    pub repeat_listeners: f64,
    pub follows_earned: u32,
    pub schedule_reliability: f64,
    pub verified: bool,
    pub moderation_rate: f64,
    pub fraud_confidence: f64,
}
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct QualityScore {
    pub version: &'static str,
    pub total: f64,
    pub bayesian_rating: f64,
    pub retention: f64,
    pub repeat_listeners: f64,
    pub follows_earned: f64,
    pub schedule_reliability: f64,
    pub verified: f64,
    pub moderation_penalty: f64,
    pub fraud_penalty: f64,
}

pub fn host_quality_v1(s: QualitySignals) -> QualityScore {
    let rating = (s.rating_sum + 3.8 * 8.0) / (s.rating_count as f64 + 8.0) / 5.0;
    let retention = s.retention.clamp(0.0, 1.0);
    let repeat = s.repeat_listeners.clamp(0.0, 1.0);
    let follows = (s.follows_earned.min(100) as f64 / 100.0).sqrt();
    let schedule = s.schedule_reliability.clamp(0.0, 1.0);
    let verified = if s.verified { 0.05 } else { 0.0 };
    let moderation_penalty = s.moderation_rate.clamp(0.0, 1.0) * 0.25;
    let fraud_penalty = s.fraud_confidence.clamp(0.0, 1.0) * 0.50;
    let total = (rating * 0.40
        + retention * 0.20
        + repeat * 0.15
        + follows * 0.10
        + schedule * 0.10
        + verified
        - moderation_penalty
        - fraud_penalty)
        .clamp(0.0, 1.0);
    QualityScore {
        version: "host-quality-v1",
        total,
        bayesian_rating: rating,
        retention,
        repeat_listeners: repeat,
        follows_earned: follows,
        schedule_reliability: schedule,
        verified,
        moderation_penalty,
        fraud_penalty,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn signals() -> QualitySignals {
        QualitySignals {
            rating_sum: 0.0,
            rating_count: 0,
            retention: 0.5,
            repeat_listeners: 0.5,
            follows_earned: 25,
            schedule_reliability: 0.5,
            verified: false,
            moderation_rate: 0.0,
            fraud_confidence: 0.0,
        }
    }
    #[test]
    fn deterministic_prior_for_new_hosts() {
        let a = host_quality_v1(signals());
        let b = host_quality_v1(signals());
        assert_eq!(a.total, b.total);
        assert!((a.bayesian_rating - 0.76).abs() < 1e-10);
    }
    #[test]
    fn penalties_are_bounded_and_reduce_score() {
        let base = host_quality_v1(signals());
        let mut bad = signals();
        bad.moderation_rate = 4.0;
        bad.fraud_confidence = 3.0;
        let scored = host_quality_v1(bad);
        assert_eq!(scored.moderation_penalty, 0.25);
        assert_eq!(scored.fraud_penalty, 0.5);
        assert!(scored.total < base.total);
    }
    #[test]
    fn follow_signal_is_bounded() {
        let mut a = signals();
        a.follows_earned = 100;
        let mut b = a;
        b.follows_earned = 10_000;
        assert_eq!(
            host_quality_v1(a).follows_earned,
            host_quality_v1(b).follows_earned
        );
    }
}
