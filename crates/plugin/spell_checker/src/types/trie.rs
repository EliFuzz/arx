use crate::types::{InsensitiveStr, OrderedMap};
use core::ops::RangeInclusive;
use core::str::from_utf8_unchecked;
use unicase::UniCase;

pub struct Trie<V: 'static> {
    pub root: &'static TrieNode<V>,
    pub unicode: &'static OrderedMap<InsensitiveStr<'static>, V>,
    pub range: RangeInclusive<usize>,
}

pub struct TrieNode<V: 'static> {
    pub children: TrieChild<V>,
    pub value: Option<V>,
}

pub enum TrieChild<V: 'static> {
    Nested(&'static [Option<&'static TrieNode<V>>; 26]),
    Flat(&'static OrderedMap<InsensitiveStr<'static>, V>),
}

impl<V> Trie<V> {
    #[inline]
    pub fn find(&self, word: &UniCase<&str>) -> Option<&'static V> {
        if word.into_inner().as_bytes().iter().all(|b| b.is_ascii_alphabetic()) {
            if self.range.contains(&word.len()) { self.find_ascii(word.as_bytes()) } else { None }
        } else {
            self.unicode.find(word)
        }
    }

    fn find_ascii(&self, word: &[u8]) -> Option<&'static V> {
        let mut child = &self.root;
        for i in 0..word.len() {
            match child.children {
                TrieChild::Nested(n) => {
                    let byte = word[i];
                    let index = if byte.is_ascii_lowercase() {
                        byte - b'a'
                    } else if byte.is_ascii_uppercase() {
                        byte - b'A'
                    } else {
                        return None;
                    };
                    if let Some(next) = n[index as usize].as_ref() {
                        child = next;
                    } else {
                        return None;
                    }
                }
                TrieChild::Flat(t) => {
                    let remaining = &word[i..];
                    let remaining = unsafe { from_utf8_unchecked(remaining) };
                    return t.find(&UniCase::unicode(remaining));
                }
            }
        }
        child.value.as_ref()
    }
}
