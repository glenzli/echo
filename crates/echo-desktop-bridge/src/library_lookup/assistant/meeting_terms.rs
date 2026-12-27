//! Bilingual meeting vocabulary used to check independent clues against the same passage.

#[derive(Debug)]
struct Concept {
    vocabulary: &'static [&'static str],
    anchors: &'static [&'static str],
}

const CONCEPTS: &[Concept] = &[
    Concept {
        vocabulary: &[
            "上线", "发布", "面世", "launch", "go live", "go-live", "rollout", "release",
        ],
        anchors: &["上线", "发布", "rollout", "launch"],
    },
    Concept {
        vocabulary: &[
            "延期",
            "推迟",
            "延后",
            "往后",
            "postpone",
            "delay",
            "reschedule",
        ],
        anchors: &["推迟", "延期", "postpone", "delay"],
    },
    Concept {
        vocabulary: &["防护", "安全", "security", "protection"],
        anchors: &["安全", "security", "protection"],
    },
    Concept {
        vocabulary: &[
            "核查", "审查", "核验", "检查", "验证", "audit", "review", "verify", "check",
        ],
        anchors: &["审核", "验证", "review", "check"],
    },
    Concept {
        vocabulary: &[
            "回滚",
            "回退",
            "回到上一版",
            "退回",
            "rollback",
            "roll back",
            "revert",
        ],
        anchors: &["回滚", "回退", "rollback", "revert"],
    },
    Concept {
        vocabulary: &["供应商", "供货", "供方", "vendor", "supplier"],
        anchors: &["供应商", "vendor", "supplier"],
    },
    Concept {
        vocabulary: &[
            "报价",
            "价格",
            "价钱",
            "定价",
            "pricing",
            "price",
            "quote",
            "quotation",
        ],
        anchors: &["报价", "价格", "pricing", "price"],
    },
    Concept {
        vocabulary: &[
            "预算", "经费", "资金", "拨款", "budget", "funding", "finance",
        ],
        anchors: &["预算", "经费", "budget", "funding"],
    },
    Concept {
        vocabulary: &["续约", "续签", "续订", "renewal", "renew", "re-sign"],
        anchors: &["续约", "续签", "renewal", "renew"],
    },
    Concept {
        vocabulary: &[
            "明年",
            "来年",
            "下年度",
            "下一年",
            "next year",
            "following year",
        ],
        anchors: &["明年", "来年", "next year"],
    },
    Concept {
        vocabulary: &[
            "确认",
            "核准",
            "验证",
            "已通过",
            "confirmed",
            "approved",
            "secured",
            "verified",
        ],
        anchors: &["确认", "confirmed", "approved"],
    },
];

#[derive(Debug)]
pub(super) struct MeetingTerms {
    concepts: Vec<&'static Concept>,
    relationship: bool,
    specific_constraint: bool,
}

impl MeetingTerms {
    pub(super) fn from_query(query: &str) -> Self {
        let query = query.to_lowercase();
        Self {
            concepts: CONCEPTS
                .iter()
                .filter(|concept| concept.vocabulary.iter().any(|term| mentions(&query, term)))
                .collect(),
            relationship: ["until", "before", "after", "先", "要等", "之后", "之前"]
                .iter()
                .any(|term| mentions(&query, term)),
            specific_constraint: query
                .contains(|c: char| c.is_numeric() || matches!(c, '"' | '“' | '”' | '·'))
                || [
                    "not",
                    "never",
                    "without",
                    "except",
                    "last year",
                    "没有",
                    "没通过",
                    "并未",
                    "没有通过",
                    "除了",
                    "去年",
                ]
                .iter()
                .any(|term| mentions(&query, term)),
        }
    }

    pub(super) fn anchors(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.concepts
            .iter()
            .flat_map(|concept| concept.anchors.iter().copied())
    }

    /// All identifiable clues must have support in the same passage.
    pub(super) fn supports(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.concepts
            .iter()
            .all(|concept| concept.vocabulary.iter().any(|term| mentions(&text, term)))
            && (!self.relationship
                || [
                    "until", "before", "after", "then", "先", "才", "然后", "之后", "之前", "以后",
                ]
                .iter()
                .any(|term| mentions(&text, term)))
    }

    pub(super) fn has_clues(&self) -> bool {
        !self.concepts.is_empty()
    }

    pub(super) fn can_confirm_from_source(&self) -> bool {
        self.concepts.len() >= 2 && !self.specific_constraint
    }
}

fn mentions(text: &str, term: &str) -> bool {
    if !term.is_ascii() {
        return text.contains(term);
    }
    text.match_indices(term).any(|(offset, _)| {
        let leading_boundary = !text[..offset]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        let suffix = &text[offset + term.len()..];
        let trailing_boundary = !suffix
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
            || ["s", "ed", "ing", "d"].iter().any(|ending| {
                suffix.strip_prefix(ending).is_some_and(|rest| {
                    !rest
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_alphanumeric())
                })
            });
        leading_boundary && trailing_boundary
    })
}
