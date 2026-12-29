use std::error::Error;
use std::path::Path;
use tokenizers::Tokenizer;

pub struct Prompt {
    tokenizer: Tokenizer,
    pub cls_id: u32,
    pub sep_id: u32,
    pub pad_id: u32,
    pub mask_id: u32,
    max_len: usize,
}

fn special_id(tokenizer: &Tokenizer, token: &str) -> Result<u32, Box<dyn Error + Send + Sync>> {
    tokenizer.token_to_id(token).ok_or_else(|| format!("tokenizer has no '{token}' token").into())
}

impl Prompt {
    pub fn load(settings_path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut tokenizer = Tokenizer::from_file(settings_path)?;
        let cls_id = special_id(&tokenizer, "[CLS]")?;
        let sep_id = special_id(&tokenizer, "[SEP]")?;
        let pad_id = special_id(&tokenizer, "[PAD]")?;
        let mask_id = special_id(&tokenizer, "[MASK]")?;
        tokenizer.set_encode_special_tokens(true);
        Ok(Self { tokenizer, cls_id, sep_id, pad_id, mask_id, max_len: 2048 })
    }

    pub fn encode(
        &self,
        instructions: &str,
        options: &[(String, Option<String>)],
        state: &str,
    ) -> Result<Vec<u32>, Box<dyn Error + Send + Sync>> {
        let question = self.tokens(&format!("question: {instructions}"))?;
        let mut markers = Vec::new();
        for (label, description) in options {
            let option = match description {
                Some(description) if !description.is_empty() && description != label => {
                    format!(" {label}: {description}")
                }
                _ => format!(" {label}"),
            };
            markers.push(self.mask_id);
            markers.extend(self.tokens(&option)?);
        }
        let state = self.tokens(&format!("input: {state}"))?;
        let room = self.max_len.saturating_sub(question.len() + markers.len() + 4);
        let kept_state = &state[..state.len().min(room)];
        let (cls, sep) = ([self.cls_id], [self.sep_id]);
        Ok([&cls[..], &question, &sep, &markers, &sep, kept_state, &sep].concat())
    }

    fn tokens(&self, text: &str) -> Result<Vec<u32>, Box<dyn Error + Send + Sync>> {
        Ok(self.tokenizer.encode(text, false)?.get_ids().to_vec())
    }
}
