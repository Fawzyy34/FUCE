#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Compatibility {
    Incompatible,
    Unknown,
    Declared,
    Confirmed,
}

impl Compatibility {
    pub fn label(self) -> &'static str {
        match self {
            Self::Confirmed => "Confirmée",
            Self::Declared => "Déclarée",
            Self::Unknown => "Inconnue",
            Self::Incompatible => "Incompatible",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompatibilityScope<'a> {
    pub game: &'a str,
    pub build: &'a str,
    pub platform: &'a str,
    pub edition: &'a str,
    pub engine: &'a str,
    pub engine_version: &'a str,
    pub tophat_version: Option<&'a str>,
    pub fuce_version: &'a str,
}

impl CompatibilityScope<'_> {
    fn complete(&self) -> bool {
        let required = [
            self.game,
            self.build,
            self.platform,
            self.edition,
            self.engine,
            self.engine_version,
            self.fuce_version,
        ];
        let uses_tophat =
            self.engine.eq_ignore_ascii_case("Wand") || self.engine.eq_ignore_ascii_case("WeMod");
        required.into_iter().all(|part| !part.trim().is_empty())
            && self
                .tophat_version
                .map_or(!uses_tophat, |part| !part.trim().is_empty())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CompatibilityEvidence<'a> {
    pub scope: CompatibilityScope<'a>,
    pub revision: &'a str,
    pub compatibility: Compatibility,
    pub source: &'a str,
}

#[derive(Clone, Copy, Debug)]
pub struct CriterionRating<'a> {
    pub percent: u8,
    pub basis: &'a str,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Criteria<'a> {
    pub confidence: Option<CriterionRating<'a>>,
    pub functionality: Option<CriterionRating<'a>>,
    pub maintenance: Option<CriterionRating<'a>>,
    pub ergonomics: Option<CriterionRating<'a>>,
}

impl Criteria<'_> {
    fn add_to_compatibility(self) -> Option<u16> {
        let criteria = [
            (self.confidence, 25),
            (self.functionality, 20),
            (self.maintenance, 10),
            (self.ergonomics, 10),
        ];
        let mut points = 35 * 100;
        for (rating, weight) in criteria {
            let rating =
                rating.filter(|value| value.percent <= 100 && !value.basis.trim().is_empty())?;
            points += u16::from(rating.percent) * weight;
        }
        Some(points)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RankingCandidate<'a> {
    pub provider: &'a str,
    pub id: &'a str,
    pub revision: Option<&'a str>,
    pub provenance: Option<&'a str>,
    pub features: &'a [&'a str],
    pub suspicious: bool,
    pub evidence: &'a [CompatibilityEvidence<'a>],
    pub criteria: Criteria<'a>,
}

#[derive(Clone, Copy, Debug)]
pub struct RankedCandidate<'a> {
    pub candidate: RankingCandidate<'a>,
    pub compatibility: Compatibility,
    pub evidence: Option<&'a str>,
    pub score: Option<u16>,
    pub rank: Option<usize>,
    pub reason: &'static str,
}

impl RankedCandidate<'_> {
    pub fn stars(&self) -> Option<f32> {
        self.score.map(|points| f32::from(points) / 2000.0)
    }
}

pub fn rank_candidates<'a>(
    scope: Option<&CompatibilityScope<'_>>,
    candidates: &[RankingCandidate<'a>],
) -> Vec<RankedCandidate<'a>> {
    let scope = scope.filter(|scope| scope.complete());
    let mut results = Vec::with_capacity(candidates.len());
    for &candidate in candidates {
        let evidence = candidate
            .evidence
            .iter()
            .filter(|item| {
                scope == Some(&item.scope)
                    && candidate.revision == Some(item.revision)
                    && !item.revision.trim().is_empty()
                    && !item.source.trim().is_empty()
            })
            .max_by_key(|item| {
                // A failed exact match blocks ranking even if another observation succeeded.
                (
                    item.compatibility == Compatibility::Incompatible,
                    item.compatibility,
                )
            });
        let compatibility = evidence.map_or(Compatibility::Unknown, |item| item.compatibility);
        let (score, reason) = match compatibility {
            _ if candidate.suspicious => (None, "Fichier signalé comme suspect."),
            Compatibility::Incompatible => {
                (None, "Incompatibilité constatée pour cette configuration.")
            }
            Compatibility::Unknown => (
                None,
                "Aucune preuve de compatibilité pour cette configuration.",
            ),
            Compatibility::Declared => (
                None,
                "Compatibilité déclarée, en attente d’un essai sur cette configuration.",
            ),
            Compatibility::Confirmed
                if candidate
                    .provenance
                    .is_none_or(|source| source.trim().is_empty()) =>
            {
                (None, "Provenance insuffisamment documentée.")
            }
            Compatibility::Confirmed => match candidate.criteria.add_to_compatibility() {
                Some(points) => (
                    Some(points),
                    "Compatibilité confirmée et cinq critères documentés.",
                ),
                None => (
                    None,
                    "Compatibilité confirmée, critères de classement incomplets.",
                ),
            },
        };
        results.push(RankedCandidate {
            candidate,
            compatibility,
            evidence: evidence.map(|item| item.source),
            score,
            rank: None,
            reason,
        });
    }
    results.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.candidate.suspicious.cmp(&b.candidate.suspicious))
            .then_with(|| b.compatibility.cmp(&a.compatibility))
            .then_with(|| a.candidate.provider.cmp(b.candidate.provider))
            .then_with(|| a.candidate.id.cmp(b.candidate.id))
    });
    for (index, scored) in results
        .iter_mut()
        .take_while(|item| item.score.is_some())
        .enumerate()
    {
        scored.rank = Some(index + 1);
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCOPE: CompatibilityScope<'static> = CompatibilityScope {
        game: "steam:1809540",
        build: "12345",
        platform: "Steam",
        edition: "standard",
        engine: "Wand",
        engine_version: "12.50.0",
        tophat_version: Some("2.2.1"),
        fuce_version: "0.1.0",
    };

    fn evidence(compatibility: Compatibility) -> CompatibilityEvidence<'static> {
        CompatibilityEvidence {
            scope: SCOPE,
            revision: "demo-revision",
            compatibility,
            source: "test fixture with an exact configuration",
        }
    }

    fn candidate<'a>(evidence: &'a [CompatibilityEvidence<'a>]) -> RankingCandidate<'a> {
        let rated = |percent| {
            Some(CriterionRating {
                percent,
                basis: "test fixture with assessed criteria",
            })
        };
        RankingCandidate {
            provider: "example",
            id: "mod",
            revision: Some("demo-revision"),
            provenance: Some("publisher fixture"),
            features: &["fixture feature"],
            suspicious: false,
            evidence,
            criteria: Criteria {
                confidence: rated(80),
                functionality: rated(75),
                maintenance: rated(50),
                ergonomics: rated(90),
            },
        }
    }

    #[test]
    fn applies_the_requested_weights_and_ranks_only_supported_candidates() {
        let confirmed = [evidence(Compatibility::Confirmed)];
        let complete = candidate(&confirmed);
        let candidates = [
            RankingCandidate {
                id: "z",
                ..complete
            },
            RankingCandidate {
                id: "b",
                suspicious: true,
                ..complete
            },
            RankingCandidate {
                id: "a",
                ..complete
            },
        ];
        let results = rank_candidates(Some(&SCOPE), &candidates);
        assert_eq!(results[0].candidate.id, "a");
        assert_eq!(results[0].score, Some(8400));
        assert_eq!(results[0].stars(), Some(4.2));
        assert_eq!(results[0].rank, Some(1));
        assert_eq!(results[1].rank, Some(2));
        assert_eq!(results[2].rank, None);
    }

    #[test]
    fn requires_the_exact_configuration_and_artifact_revision() {
        let confirmed = [evidence(Compatibility::Confirmed)];
        let entry = candidate(&confirmed);
        let variants = [
            CompatibilityScope {
                game: "steam:99999",
                ..SCOPE
            },
            CompatibilityScope {
                build: "12346",
                ..SCOPE
            },
            CompatibilityScope {
                edition: "other",
                ..SCOPE
            },
            CompatibilityScope {
                platform: "GOG",
                ..SCOPE
            },
            CompatibilityScope {
                engine_version: "12.75.0",
                ..SCOPE
            },
            CompatibilityScope {
                tophat_version: None,
                ..SCOPE
            },
            CompatibilityScope {
                fuce_version: "0.2.0",
                ..SCOPE
            },
        ];
        for scope in variants {
            let result = rank_candidates(Some(&scope), &[entry]);
            assert_eq!(result[0].compatibility, Compatibility::Unknown);
            assert_eq!(result[0].rank, None);
        }
        let changed_revision = RankingCandidate {
            revision: Some("replaced"),
            ..entry
        };
        let absent_scope = rank_candidates(None, &[entry]);
        let changed_artifact = rank_candidates(Some(&SCOPE), &[changed_revision]);
        assert_eq!(absent_scope[0].compatibility, Compatibility::Unknown);
        assert_eq!(changed_artifact[0].compatibility, Compatibility::Unknown);
    }

    #[test]
    fn leaves_declarations_missing_criteria_and_conflicting_results_unrated() {
        let declared = [evidence(Compatibility::Declared)];
        let confirmed = [evidence(Compatibility::Confirmed)];
        let conflict = [
            evidence(Compatibility::Confirmed),
            evidence(Compatibility::Incompatible),
        ];
        let entries = [
            candidate(&declared),
            RankingCandidate {
                criteria: Criteria::default(),
                ..candidate(&confirmed)
            },
            candidate(&conflict),
        ];
        let results = rank_candidates(Some(&SCOPE), &entries);
        assert_eq!(results[0].compatibility, Compatibility::Confirmed);
        assert_eq!(results[1].compatibility, Compatibility::Declared);
        assert_eq!(results[2].compatibility, Compatibility::Incompatible);
        assert!(results.iter().all(|entry| entry.score.is_none()));
    }
}
