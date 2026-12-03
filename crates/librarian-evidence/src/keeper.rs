//! What the builder asks of whoever keeps a run's records, when what it needs is only known while
//! checking: the suggestion a selection cites, the graph its labels come from, the LACUNA of a send
//! a lacuna round names. No measure: a suggestion reads none since step 5a. The keeper reads them where it keeps them and hands them over as they are;
//! the builder never reads a file. An error is the keeper's own message, and the builder refuses
//! with it as it is.
pub trait Keeper {
    /// The bytes of the suggestion record kept under this hash.
    fn suggestion(&self, sha256: &str) -> Result<Vec<u8>, String>;
    /// The bytes of the run's graph (graph v2), for the labels a selection is shown with.
    fn graph(&self) -> Result<Vec<u8>, String>;
    /// The LACUNA texts of one send of one question.
    fn lacunas(&self, turn: &str, send: &str) -> Result<Vec<String>, String>;
}
