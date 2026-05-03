use crate::tax::{LawDocument, Revision, SearchHit};

#[derive(Debug)]
pub enum AppEvent {
    SearchOk(Vec<SearchHit>),
    SearchErr(String),
    LawOk(Box<LawDocument>),
    LawErr(String),
    RevisionsOk(Vec<Revision>),
    RevisionsErr(String),
    Delta(String),
    StreamDone,
    StreamErr(String),
}
