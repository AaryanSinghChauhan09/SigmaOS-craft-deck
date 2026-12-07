#![forbid(unsafe_code)]
//! Craft presentation deck builder and exporter for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by presentation deck operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeckError {
    #[error("slide index {0} out of bounds")]
    SlideOutOfBounds(usize),
    #[error("cannot delete the last remaining slide")]
    CannotDeleteLastSlide,
}

/// Supported slide layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlideLayout {
    Title,
    Content,
    TwoColumn,
    Quote,
}

/// A single presentation slide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slide {
    pub layout: SlideLayout,
    pub title: String,
    pub bullets: Vec<String>,
    pub notes: String,
}

/// Ordered presentation deck with HTML and Markdown exporters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    pub title: String,
    pub slides: Vec<Slide>,
}

impl Deck {
    /// Creates a new deck seeded with a title slide.
    pub fn new(title: impl Into<String>) -> Self {
        let title = title.into();
        Self {
            slides: vec![Slide {
                layout: SlideLayout::Title,
                title: title.clone(),
                bullets: Vec::new(),
                notes: String::new(),
            }],
            title,
        }
    }

    /// Appends a slide and returns its zero-based index.
    pub fn add_slide(&mut self, slide: Slide) -> usize {
        self.slides.push(slide);
        self.slides.len() - 1
    }

    /// Moves a slide from `from` to `to`.
    pub fn move_slide(&mut self, from: usize, to: usize) -> Result<(), DeckError> {
        if from >= self.slides.len() {
            return Err(DeckError::SlideOutOfBounds(from));
        }
        if to >= self.slides.len() {
            return Err(DeckError::SlideOutOfBounds(to));
        }
        let item = self.slides.remove(from);
        self.slides.insert(to, item);
        Ok(())
    }

    /// Removes a slide unless it is the last remaining slide.
    pub fn remove_slide(&mut self, idx: usize) -> Result<Slide, DeckError> {
        if idx >= self.slides.len() {
            return Err(DeckError::SlideOutOfBounds(idx));
        }
        if self.slides.len() <= 1 {
            return Err(DeckError::CannotDeleteLastSlide);
        }
        Ok(self.slides.remove(idx))
    }

    /// Exports the deck as standalone Markdown.
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        for (i, s) in self.slides.iter().enumerate() {
            if i > 0 {
                out.push_str("\n---\n\n");
            }
            out.push_str(&format!("# {}\n", s.title));
            for b in &s.bullets {
                out.push_str(&format!("- {b}\n"));
            }
        }
        out
    }

    /// Exports the deck as a self-contained HTML document.
    pub fn to_html_deck(&self) -> String {
        let mut sections = String::new();
        for s in &self.slides {
            let items: String = s
                .bullets
                .iter()
                .map(|b| format!("<li>{}</li>", escape_html(b)))
                .collect();
            sections.push_str(&format!(
                "<section class=\"slide\"><h1>{}</h1><ul>{items}</ul></section>\n",
                escape_html(&s.title)
            ));
        }
        format!(
            "<!DOCTYPE html><html><meta charset=\"utf-8\"><title>{}</title><body>{sections}</body></html>",
            escape_html(&self.title)
        )
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deck_add_reorder_and_export_aaa() {
        // Arrange
        let mut deck = Deck::new("SigmaOS Roadmap");
        let idx = deck.add_slide(Slide {
            layout: SlideLayout::Content,
            title: "Milestones".into(),
            bullets: vec!["Offline PWA".into(), "Rust Core".into()],
            notes: "Key talking points".into(),
        });

        // Act
        deck.move_slide(idx, 0).unwrap();
        let md = deck.to_markdown();
        let html = deck.to_html_deck();

        // Assert
        assert_eq!(deck.slides[0].title, "Milestones");
        assert!(md.contains("- Offline PWA"));
        assert!(html.contains("<h1>Milestones</h1>"));
    }

    #[test]
    fn test_cannot_delete_last_slide_or_out_of_bounds_aaa() {
        // Arrange
        let mut deck = Deck::new("Single");

        // Act
        let del_last = deck.remove_slide(0);
        let bad_move = deck.move_slide(0, 5);

        // Assert
        assert_eq!(del_last, Err(DeckError::CannotDeleteLastSlide));
        assert_eq!(bad_move, Err(DeckError::SlideOutOfBounds(5)));
    }
}
