/// Provides AI provider clients and chat message types.
pub mod client;
/// Derives mood state from current infrastructure status.
pub mod mood;
/// Builds Shorekeeper's response voice and text transformations.
pub mod persona;

pub use client::{AIProviderResolved, AIProviderStatus, AIService, AiError, ChatMessage};
pub use mood::{calculate_mood, MoodState, SKMood, ServerStatus, PRAISE_KEYWORDS};
pub use persona::{pick, remove_emoji, shorekeeper_prompt, wrap_with_sk_voice, Teks};
