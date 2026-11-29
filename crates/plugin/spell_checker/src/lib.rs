mod allowed;
mod english;
mod parser;
mod run;
mod tokenizer;
mod types;
mod varcon;
mod word;

pub use run::{TypoResult, typos};
use tokenizer::{Case, Dictionary, Identifier, Status, Word};
