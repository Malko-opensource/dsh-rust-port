#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PairingLocaleKey {
    #[serde(rename = "pairTitle")] V_pairTitle,
    #[serde(rename = "pairHint")] V_pairHint,
    #[serde(rename = "pairCreating")] V_pairCreating,
    #[serde(rename = "pairWaiting")] V_pairWaiting,
    #[serde(rename = "pairCancelling")] V_pairCancelling,
    #[serde(rename = "pairReplacing")] V_pairReplacing,
    #[serde(rename = "pairChecking")] V_pairChecking,
    #[serde(rename = "pairRecovering")] V_pairRecovering,
    #[serde(rename = "pairRateLimited")] V_pairRateLimited,
    #[serde(rename = "pairRateLimitError")] V_pairRateLimitError,
    #[serde(rename = "pairCheckError")] V_pairCheckError,
    #[serde(rename = "pairCode")] V_pairCode,
    #[serde(rename = "pairRemaining")] V_pairRemaining,
    #[serde(rename = "pairDenied")] V_pairDenied,
    #[serde(rename = "pairExpired")] V_pairExpired,
    #[serde(rename = "pairError")] V_pairError,
    #[serde(rename = "pairCreateError")] V_pairCreateError,
    #[serde(rename = "pairCancel")] V_pairCancel,
    #[serde(rename = "pairAgain")] V_pairAgain,
}
impl T_PairingLocaleKey {
    pub const ALL: &'static [Self] = &[Self::V_pairTitle, Self::V_pairHint, Self::V_pairCreating, Self::V_pairWaiting, Self::V_pairCancelling, Self::V_pairReplacing, Self::V_pairChecking, Self::V_pairRecovering, Self::V_pairRateLimited, Self::V_pairRateLimitError, Self::V_pairCheckError, Self::V_pairCode, Self::V_pairRemaining, Self::V_pairDenied, Self::V_pairExpired, Self::V_pairError, Self::V_pairCreateError, Self::V_pairCancel, Self::V_pairAgain];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pairTitle => "pairTitle",
            Self::V_pairHint => "pairHint",
            Self::V_pairCreating => "pairCreating",
            Self::V_pairWaiting => "pairWaiting",
            Self::V_pairCancelling => "pairCancelling",
            Self::V_pairReplacing => "pairReplacing",
            Self::V_pairChecking => "pairChecking",
            Self::V_pairRecovering => "pairRecovering",
            Self::V_pairRateLimited => "pairRateLimited",
            Self::V_pairRateLimitError => "pairRateLimitError",
            Self::V_pairCheckError => "pairCheckError",
            Self::V_pairCode => "pairCode",
            Self::V_pairRemaining => "pairRemaining",
            Self::V_pairDenied => "pairDenied",
            Self::V_pairExpired => "pairExpired",
            Self::V_pairError => "pairError",
            Self::V_pairCreateError => "pairCreateError",
            Self::V_pairCancel => "pairCancel",
            Self::V_pairAgain => "pairAgain",
        }
    }
}
