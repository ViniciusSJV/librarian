//! The catalog (RD-54, RD-60): every gap, cut, refusal, error and adjustment the back-end says,
//! each with a fixed identifier, a kind and a short fixed English sentence. Data never goes in the
//! sentence: it goes in `details`. The list is closed by the contract version: the gap and cut
//! identifiers are the `CatalogId` enum of `docs/plano/contrato/delivery-v0.schema.json`, and a
//! test keeps the two equal. Seals, the `basis` of a verdict and the `call_kind` of a call are
//! closed lists of the same contract, kept here too.
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};
use std::fmt;

/// Where an entry may appear (RD-60): the delivery carries gaps and cuts; the claims gate result,
/// refusals and adjustments; a route's error response, errors (and the refusal of a check the route
/// runs, RD-94).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Gap,
    Cut,
    Refusal,
    Error,
    Adjustment,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Gap => "gap",
            Kind::Cut => "cut",
            Kind::Refusal => "refusal",
            Kind::Error => "error",
            Kind::Adjustment => "adjustment",
        }
    }
}

macro_rules! catalog {
    ($($variant:ident = $id:literal, $kind:ident, $message:literal;)*) => {
        /// Every identifier of contract v0. A new one is a new contract version (RD-54).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Id { $($variant),* }

        impl Id {
            pub const ALL: &'static [Id] = &[$(Id::$variant),*];

            pub fn as_str(self) -> &'static str {
                match self { $(Id::$variant => $id),* }
            }

            pub fn kind(self) -> Kind {
                match self { $(Id::$variant => Kind::$kind),* }
            }

            /// The fixed sentence: the same bytes every time.
            pub fn message(self) -> &'static str {
                match self { $(Id::$variant => $message),* }
            }

            pub fn parse(text: &str) -> Option<Id> {
                match text { $($id => Some(Id::$variant),)* _ => None }
            }
        }
    };
}

catalog! {
    // gap: the Librarian does not know.
    NoCandidateInProject = "NO_CANDIDATE_IN_PROJECT", Gap, "No declaration of the project matches the call.";
    AboveCandidateLimit = "ABOVE_CANDIDATE_LIMIT", Gap, "The written name matches more declarations than the limit; none was linked.";
    SameNameCandidates = "SAME_NAME_CANDIDATES", Gap, "Several declarations of the project match the written name; the code does not decide which.";
    DispatchBodies = "DISPATCH_BODIES", Gap, "Several bodies of the project may run; the object's class decides which.";
    SingleSameNameCandidate = "SINGLE_SAME_NAME_CANDIDATE", Gap, "Only one declaration matches the written name; nothing else confirms it.";
    ReceiverTypeNotWritten = "RECEIVER_TYPE_NOT_WRITTEN", Gap, "The receiver's type is not written in the code; it is not inferred.";
    TestOnlyCandidate = "TEST_ONLY_CANDIDATE", Gap, "The only matching declaration is test code; production code is not linked to it with certainty.";
    FileNotRead = "FILE_NOT_READ", Gap, "A file could not be read; its declarations are missing.";
    FileTypeNotExtracted = "FILE_TYPE_NOT_EXTRACTED", Gap, "Files of this type are not extracted.";
    FieldWriteNotDistinguished = "FIELD_WRITE_NOT_DISTINGUISHED", Gap, "The Python reader does not tell a field write from a read.";
    FieldWriterNotFound = "FIELD_WRITER_NOT_FOUND", Gap, "No write of this field was found in the project.";
    FieldWriteReceiverUnknown = "FIELD_WRITE_RECEIVER_UNKNOWN", Gap, "The field is also written through receivers of unknown type.";
    TypeReferenceAmbiguous = "TYPE_REFERENCE_AMBIGUOUS", Gap, "The written type name matches several declarations.";
    DynamicAccess = "DYNAMIC_ACCESS", Gap, "The name is used dynamically (getattr, a string); it is not followed.";
    MacroNotExpanded = "MACRO_NOT_EXPANDED", Gap, "Macro contents are not expanded; calls inside them are not seen.";
    CfgNotEvaluated = "CFG_NOT_EVALUATED", Gap, "cfg conditions are not evaluated.";
    DecoratorNotEvaluated = "DECORATOR_NOT_EVALUATED", Gap, "Decorators are not evaluated.";
    ListNotRecognized = "LIST_NOT_RECOGNIZED", Gap, "A list not built by a literal is not recognized as a list.";
    BehaviorNotExtracted = "BEHAVIOR_NOT_EXTRACTED", Gap, "Conditions, alternative paths and invariants are not extracted.";
    DashedNotFollowed = "DASHED_NOT_FOLLOWED", Gap, "The traversal stopped at a dashed link without a person's review.";
    NoLexicalEvidence = "NO_LEXICAL_EVIDENCE", Gap, "The search found no lexical evidence for the question.";
    FewerHitsThanRequested = "FEWER_HITS_THAN_REQUESTED", Gap, "The search returned fewer candidates than requested.";

    // cut: left out by a limit.
    NodeLimit = "NODE_LIMIT", Cut, "The node limit was reached; the traversal stopped here.";
    DepthLimit = "DEPTH_LIMIT", Cut, "The depth limit was reached; the traversal stopped here.";
    RelationKindNotComputed = "RELATION_KIND_NOT_COMPUTED", Cut, "This kind of relation is not computed by this version.";
    ByteBudgetLimit = "BYTE_BUDGET_LIMIT", Cut, "Left out: the byte budget was reached.";
    ItemLimit = "ITEM_LIMIT", Cut, "Left out: the item limit was reached.";
    TestCodeLeftOut = "TEST_CODE_LEFT_OUT", Cut, "Test code was left out.";
    OwnerContextLimit = "OWNER_CONTEXT_LIMIT", Cut, "The owner context was cut at its limit.";
    ExcerptByteLimit = "EXCERPT_BYTE_LIMIT", Cut, "An excerpt was cut at its byte limit.";

    // refusal: the claims check.
    InvalidResponseSchema = "INVALID_RESPONSE_SCHEMA", Refusal, "The answer is not in the requested format.";
    InvalidVersionOrEmptyClaims = "INVALID_VERSION_OR_EMPTY_CLAIMS", Refusal, "The answer has the wrong version or no claims.";
    InvalidOrDuplicateClaim = "INVALID_OR_DUPLICATE_CLAIM", Refusal, "A claim has no id or no text, or is repeated.";
    PermissionNotGranted = "PERMISSION_NOT_GRANTED", Refusal, "The claim uses a permission the request did not grant.";
    MissingPremises = "MISSING_PREMISES", Refusal, "An inference without premises.";
    MissingVerificationPlan = "MISSING_VERIFICATION_PLAN", Refusal, "A hypothesis without a verification plan.";
    UnexpectedPremises = "UNEXPECTED_PREMISES", Refusal, "Premises in a claim that is not an inference.";
    UnexpectedVerificationPlan = "UNEXPECTED_VERIFICATION_PLAN", Refusal, "A verification plan in a claim that is not a hypothesis.";
    MissingCitation = "MISSING_CITATION", Refusal, "A claim without citations.";
    UnknownEvidence = "UNKNOWN_EVIDENCE", Refusal, "A citation names evidence that was not delivered.";
    WrongPath = "WRONG_PATH", Refusal, "A citation names the wrong file.";
    CitationOutOfRange = "CITATION_OUT_OF_RANGE", Refusal, "A citation is outside the delivered lines.";
    QuoteMismatch = "QUOTE_MISMATCH", Refusal, "The quoted text is not the code at those lines.";
    MissingLocation = "MISSING_LOCATION", Refusal, "A fact without a location.";
    LocationRequiresFact = "LOCATION_REQUIRES_FACT", Refusal, "A location in a claim that is not a fact.";
    LocationUnknownEvidence = "LOCATION_UNKNOWN_EVIDENCE", Refusal, "The location names evidence that was not delivered.";
    LocationWrongPath = "LOCATION_WRONG_PATH", Refusal, "The location names the wrong file.";
    LocationUnknownSymbol = "LOCATION_UNKNOWN_SYMBOL", Refusal, "The location names a symbol that is not there.";
    LocationOperationOutOfRange = "LOCATION_OPERATION_OUT_OF_RANGE", Refusal, "The operation lines are outside the symbol.";
    LocationOperationIncludesDeclaration = "LOCATION_OPERATION_INCLUDES_DECLARATION", Refusal, "The operation lines include the declaration line.";
    LocationOperationIsWholeBody = "LOCATION_OPERATION_IS_WHOLE_BODY", Refusal, "The operation lines are the whole body.";
    LocationDeclarationNotCited = "LOCATION_DECLARATION_NOT_CITED", Refusal, "The declaration line is not cited.";
    LocationOperationNotCited = "LOCATION_OPERATION_NOT_CITED", Refusal, "The operation lines are not cited.";
    EditsMalformed = "EDITS_MALFORMED", Refusal, "An edit does not have the requested shape.";
    EditsOutsideEvidence = "EDITS_OUTSIDE_EVIDENCE", Refusal, "An edit is outside the delivered lines.";
    EditsUnknownPath = "EDITS_UNKNOWN_PATH", Refusal, "An edit names a file that was not delivered.";
    EditsRequireHypothesis = "EDITS_REQUIRE_HYPOTHESIS", Refusal, "Edits outside a hypothesis.";
    EditsChangeUncitedLines = "EDITS_CHANGE_UNCITED_LINES", Refusal, "An edit replaces lines the claim did not cite.";
    EditsNoChange = "EDITS_NO_CHANGE", Refusal, "An edit changes nothing.";
    EditsRewriteNotWholeDeclaration = "EDITS_REWRITE_NOT_WHOLE_DECLARATION", Refusal, "An edit rewrites only part of the declaration.";
    EditsUnbalanced = "EDITS_UNBALANCED", Refusal, "An edit does not keep the delimiters it removes balanced.";
    EditsOverlap = "EDITS_OVERLAP", Refusal, "Edits overlap.";
    PatchRequiresHypothesis = "PATCH_REQUIRES_HYPOTHESIS", Refusal, "A patch outside a hypothesis.";
    PatchMalformed = "PATCH_MALFORMED", Refusal, "The patch is not a readable diff.";
    PatchOutsideEvidence = "PATCH_OUTSIDE_EVIDENCE", Refusal, "The patch is outside the delivered lines.";
    PatchUnknownPath = "PATCH_UNKNOWN_PATH", Refusal, "The patch names a file that was not delivered.";
    PatchDoesNotApply = "PATCH_DOES_NOT_APPLY", Refusal, "The patch does not apply to the code.";
    PatchChangesUncitedLines = "PATCH_CHANGES_UNCITED_LINES", Refusal, "The patch removes lines the claim did not cite.";
    TextCitesUncitedLine = "TEXT_CITES_UNCITED_LINE", Refusal, "The text names a line the claim did not cite.";
    TextQuotesUncitedCode = "TEXT_QUOTES_UNCITED_CODE", Refusal, "The text quotes code outside the cited lines.";
    TextLineLacksNamedCode = "TEXT_LINE_LACKS_NAMED_CODE", Refusal, "A line the text names does not have the code it names.";

    // refusal: the package and question checks (levels integrity, sources, rebuild; RD-102).
    QueryMismatch = "QUERY_MISMATCH", Refusal, "The query is not the one bound to the package.";
    PackageMissing = "PACKAGE_MISSING", Refusal, "The question has no evidence package.";
    PackageCheckFailed = "PACKAGE_CHECK_FAILED", Refusal, "The evidence package does not check; nothing was sent.";
    PackageRecordMismatch = "PACKAGE_RECORD_MISMATCH", Refusal, "A prepared record differs from the package.";
    PreparedQueryMissing = "PREPARED_QUERY_MISSING", Refusal, "The question has no prepared query; nothing was sent.";
    CriteriaMismatch = "CRITERIA_MISMATCH", Refusal, "The prior criteria differ from the recorded ones; nothing was sent.";
    ProseQuestionNotChecked = "PROSE_QUESTION_NOT_CHECKED", Refusal, "The question was asked in prose; only claims are checked.";
    SelectionRefused = "SELECTION_REFUSED", Refusal, "The selection was refused; no question was created.";
    GapComplementInvalid = "GAP_COMPLEMENT_INVALID", Refusal, "What a gap round added is not what the question holds.";
    GapComplementNotRequested = "GAP_COMPLEMENT_NOT_REQUESTED", Refusal, "A declaration was added that no gap asked for.";

    // refusal: approving a fact (the mechanical and send_link checks, RD-39) and the review.
    FactAlreadyPromoted = "FACT_ALREADY_PROMOTED", Refusal, "The claim was already promoted.";
    ReviewNoteMissing = "REVIEW_NOTE_MISSING", Refusal, "The approval needs a note saying why the claim is true.";
    ChangeFactNotAccepted = "CHANGE_FACT_NOT_ACCEPTED", Refusal, "No change fact is approved until step 8.";
    FactWithoutLocation = "FACT_WITHOUT_LOCATION", Refusal, "A fact needs a location to be approved.";
    KindNotPromotable = "KIND_NOT_PROMOTABLE", Refusal, "Only a fact can be approved.";
    SendLinkMismatch = "SEND_LINK_MISMATCH", Refusal, "The send is not bound to the checked question.";
    MechanicalCheckFailed = "MECHANICAL_CHECK_FAILED", Refusal, "The answer does not pass the mechanical check.";
    ClaimsCheckMissing = "CLAIMS_CHECK_MISSING", Refusal, "The send has no claims check.";
    ResponseMismatch = "RESPONSE_MISMATCH", Refusal, "The preserved answer differs from the checked one.";
    ResponseUnreadable = "RESPONSE_UNREADABLE", Refusal, "The answer is not readable claims JSON.";
    ClaimNotFound = "CLAIM_NOT_FOUND", Refusal, "No claim with this id in the answer.";
    ResponseNotPreserved = "RESPONSE_NOT_PRESERVED", Refusal, "The send's answer was not preserved.";
    ReviewerMissing = "REVIEWER_MISSING", Refusal, "The review does not say who reviewed.";
    ReviewByAgent = "REVIEW_BY_AGENT", Refusal, "A review is a person's; an agent cannot give it.";

    // refusal: the lexicon check.
    LexiconProposalRefused = "LEXICON_PROPOSAL_REFUSED", Refusal, "The lexicon proposal was refused.";

    // adjustment: what the claims check corrected before checking (RD-26).
    CitationRangeFromQuote = "CITATION_RANGE_FROM_QUOTE", Adjustment, "The citation lines were set from the only place the quote is found.";
    OperationRangeFromQuote = "OPERATION_RANGE_FROM_QUOTE", Adjustment, "The operation lines were set from the only place the quote is found.";
    DeclarationCitationAdded = "DECLARATION_CITATION_ADDED", Adjustment, "The citation of the declaration line was added.";
    OperationCitationAdded = "OPERATION_CITATION_ADDED", Adjustment, "The citation of the operation lines was added.";

    // error: a malformed request or an unreadable record.
    InvalidRequest = "INVALID_REQUEST", Error, "The request is malformed.";
    NotFound = "NOT_FOUND", Error, "Nothing with this name was found.";
    UnknownRoute = "UNKNOWN_ROUTE", Error, "No such route.";
    HostNotAllowed = "HOST_NOT_ALLOWED", Error, "The request host is not this studio.";
    OriginNotAllowed = "ORIGIN_NOT_ALLOWED", Error, "The request origin is not this studio.";
    InternalError = "INTERNAL_ERROR", Error, "Internal error.";
    GraphMismatch = "GRAPH_MISMATCH", Error, "The graph does not match the verified snapshots.";
    EditionProfileUnknown = "EDITION_PROFILE_UNKNOWN", Error, "The edition's extractor profile is not known.";
    EditionIntegrityFailed = "EDITION_INTEGRITY_FAILED", Error, "The edition does not verify.";
    EvidenceRecordInvalid = "EVIDENCE_RECORD_INVALID", Error, "An evidence record is invalid.";
    SelectionRecordInvalid = "SELECTION_RECORD_INVALID", Error, "A selection record is invalid.";
    DossierInvalid = "DOSSIER_INVALID", Error, "The dossier is invalid.";
    SourceChanged = "SOURCE_CHANGED", Error, "A source differs from the recorded edition.";
    CaptureCheckFailed = "CAPTURE_CHECK_FAILED", Error, "The recorded capture does not check.";
    ClaimsContextInvalid = "CLAIMS_CONTEXT_INVALID", Error, "The claims context is invalid.";
    LexiconInvalid = "LEXICON_INVALID", Error, "The lexicon is invalid.";
    InventoryRulesInvalid = "INVENTORY_RULES_INVALID", Error, "The inventory rules are invalid.";
    RulesVersionMismatch = "RULES_VERSION_MISMATCH", Error, "The record's rules are not this version's.";
    SuggestionOtherEdition = "SUGGESTION_OTHER_EDITION", Error, "The suggestion belongs to another edition.";
    ProjectRootImmutable = "PROJECT_ROOT_IMMUTABLE", Error, "A project's folder does not change; open the other folder as another project.";
    ProjectKeyTaken = "PROJECT_KEY_TAKEN", Error, "Another project already has this key; choose another.";
    WriteFailed = "WRITE_FAILED", Error, "The record could not be written.";
    WriteConflict = "WRITE_CONFLICT", Error, "A record already exists with other bytes; nothing was overwritten.";
    RecordUnreadable = "RECORD_UNREADABLE", Error, "A stored record cannot be read.";
    NothingToContinue = "NOTHING_TO_CONTINUE", Error, "No answer of that question passes the mechanical check with a location.";
    ServerAdditionsUnreadable = "SERVER_ADDITIONS_UNREADABLE", Error, "The server additions of the question cannot be read.";
    ArtifactUnreadable = "ARTIFACT_UNREADABLE", Error, "An artifact of the question cannot be read.";
    SnapshotUnavailable = "SNAPSHOT_UNAVAILABLE", Error, "A snapshot of the edition is not available.";
    ClaimsContextUnreadable = "CLAIMS_CONTEXT_UNREADABLE", Error, "The claims context cannot be read.";
    CompositionFailed = "COMPOSITION_FAILED", Error, "The package could not be composed.";
    FactsUnreadable = "FACTS_UNREADABLE", Error, "The project's facts cannot be read.";
    ProvenanceFailed = "PROVENANCE_FAILED", Error, "The provenance of the package could not be made.";
    EditionUnreadable = "EDITION_UNREADABLE", Error, "The edition cannot be read.";
    SerializationFailed = "SERIALIZATION_FAILED", Error, "The package could not be serialized.";
    PackageNotPersisted = "PACKAGE_NOT_PERSISTED", Error, "The evidence package could not be written; the question has none.";
    SelectionNotPersisted = "SELECTION_NOT_PERSISTED", Error, "The selection record could not be written; the question has no package.";
}

impl Serialize for Id {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An entry as it goes out: the identifier, its kind and fixed sentence, and the structured details.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub id: Id,
    pub details: Map<String, Value>,
}

impl Notice {
    pub fn new(id: Id) -> Self {
        Notice { id, details: Map::new() }
    }

    /// One structured detail. A detail never goes in the sentence.
    pub fn with(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.details.insert(key.to_owned(), value.into());
        self
    }

    /// The error another part raised, kept apart: its entry when it is one, its text otherwise.
    pub fn caused_by(self, cause: &(dyn std::error::Error + 'static)) -> Self {
        match notice_of(cause) {
            Some(inner) => self.with("cause", inner.to_json()),
            None => self.with("cause", cause.to_string()),
        }
    }

    pub fn kind(&self) -> Kind {
        self.id.kind()
    }

    pub fn message(&self) -> &'static str {
        self.id.message()
    }

    pub fn detail(&self, key: &str) -> Option<&Value> {
        self.details.get(key)
    }

    /// `{ id, kind, message, details? }`.
    pub fn to_json(&self) -> Value {
        let mut entry = Map::new();
        entry.insert("id".into(), self.id.as_str().into());
        entry.insert("kind".into(), self.kind().as_str().into());
        entry.insert("message".into(), self.message().into());
        if !self.details.is_empty() {
            entry.insert("details".into(), Value::Object(self.details.clone()));
        }
        Value::Object(entry)
    }
}

impl Serialize for Notice {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_json().serialize(serializer)
    }
}

/// `ID: sentence`, and the details as compact JSON when there are any.
impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.id.as_str(), self.message())?;
        if !self.details.is_empty() {
            write!(f, " {}", Value::Object(self.details.clone()))?;
        }
        Ok(())
    }
}

impl std::error::Error for Notice {}

/// The entry an error is, when it is one.
pub fn notice_of<'a>(error: &'a (dyn std::error::Error + 'static)) -> Option<&'a Notice> {
    error.downcast_ref::<Notice>()
}

/// What an error goes out as: its own entry, or `INTERNAL_ERROR` with the text it carries.
pub fn notice_for(error: &(dyn std::error::Error + 'static)) -> Notice {
    notice_of(error).cloned().unwrap_or_else(|| Notice::new(Id::InternalError).with("cause", error.to_string()))
}

macro_rules! closed {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),* }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),*];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),* }
            }

            pub fn parse(text: &str) -> Option<$name> {
                Self::ALL.iter().copied().find(|v| v.as_str() == text)
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

closed! {
    /// The seals of contract v0 (RD-58, RD-63): not catalog entries.
    Seal {
        ReviewedByPerson = "REVIEWED_BY_PERSON",
        ViaDashedAgentChoice = "VIA_DASHED_AGENT_CHOICE",
        ViaDashedFollowAll = "VIA_DASHED_FOLLOW_ALL",
        InsideLambda = "INSIDE_LAMBDA",
        OrderDependentIdentity = "ORDER_DEPENDENT_IDENTITY",
        SourceDescribesCodeNotExecution = "SOURCE_DESCRIBES_CODE_NOT_EXECUTION",
        NoRelevanceSelection = "NO_RELEVANCE_SELECTION",
        FactsApprovedByAgent = "FACTS_APPROVED_BY_AGENT",
        NotAtomicSnapshot = "NOT_ATOMIC_SNAPSHOT",
        NotSigned = "NOT_SIGNED",
        MechanicalCheckOnly = "MECHANICAL_CHECK_ONLY",
        WrittenNamesOnly = "WRITTEN_NAMES_ONLY",
        WrittenTypesOnly = "WRITTEN_TYPES_ONLY",
    }
}

closed! {
    /// Where a rule's verdict comes from (RD-58, RD-95): the written name, the caller's receiver and
    /// container, the receiver's written type, the file's imports, or the definition the caller's
    /// scope binds the name to.
    Basis {
        Name = "name",
        Receiver = "receiver",
        Type = "type",
        Import = "import",
        Scope = "scope",
    }
}

closed! {
    /// What a call does to its target (RD-74): the `relation` of `/api/calls`.
    CallKind {
        Calls = "calls",
        Instantiates = "instantiates",
        Decorates = "decorates",
    }
}

closed! {
    /// The relation kinds of contract v0 (RD-74); only `call` is computed.
    RelationKind {
        Call = "call",
        FieldRead = "field_read",
        FieldWrite = "field_write",
        ControlDependence = "control_dependence",
    }
}
