//! The plug-in players (Benjamin, 31 Dec 2026: "designing a series of plug n play AIs that can
//! help the player with all avenues of gameplay. Perhaps the player doesn't want to make in-game
//! choices... he enables the in run AI to do it for him. Maybe he wants the cpu to play the
//! lottery for him ... Maybe the player wants you to recommend meta choices for max
//! efficiency"). One module per kind of choice, each with a plain setting (what a player who
//! makes no choice gets) and the AI's own; a profile (data/progression.toml `[[profile]]`) picks
//! one of each. The same modules are meant for the game's AI panel and its cruise mode.

use super::run::ResearchMode;
use super::ProfileSpec;

/// Which body to go for (the survey's three, or the win body when in reach).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetMode {
    /// The middle offer, always: no choice made.
    Middle,
    /// The biggest the survey says takes 25 min or less.
    Safe,
    /// ... 35 min or less.
    Balanced,
    /// ... 45 min or less.
    Bold,
}

impl TargetMode {
    /// The longest a run may take by the survey's estimate (game s).
    pub fn max_eta(self) -> f64 {
        match self {
            TargetMode::Middle => f64::INFINITY,
            TargetMode::Safe => 1500.0,
            TargetMode::Balanced => 2100.0,
            TargetMode::Bold => 2700.0,
        }
    }
}

/// How the meta tree is bought.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetaMode {
    /// In the tree's order, first levels first, saving for the next (as the ladder's player).
    Order,
    /// What saves the most time on the next body for what it costs (the meta advisor).
    Efficient,
    /// The advisor, with one branch's nodes (and its capstone) first.
    Specialist(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LotteryMode {
    None,
    /// Spins with what's spare after shopping (a spin under a quarter of the core value held).
    Spare,
    /// Spins with everything left after shopping (the lottery fully used).
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteMode {
    /// Remote sites are relaunched only when the player is home between runs.
    AtHome,
    /// The site manager relaunches each the moment it's done.
    Prompt,
}

/// A player: one module for each kind of choice.
#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub research: ResearchMode,
    pub target: TargetMode,
    pub meta: MetaMode,
    pub lottery: LotteryMode,
    pub sites: SiteMode,
    /// Whether the AI makes the choices at home (a short stop) or the player does.
    pub home_ai: bool,
}

impl Player {
    pub fn from_profile(p: &ProfileSpec) -> Result<Player, String> {
        let research = match p.research.as_str() {
            "even" => ResearchMode::Even,
            "smart" => ResearchMode::Smart,
            o => return Err(format!("profile {}: research {o}?", p.name)),
        };
        let target = match p.target.as_str() {
            "middle" => TargetMode::Middle,
            "safe" => TargetMode::Safe,
            "balanced" => TargetMode::Balanced,
            "bold" => TargetMode::Bold,
            o => return Err(format!("profile {}: target {o}?", p.name)),
        };
        let meta = match p.meta.as_str() {
            "order" => MetaMode::Order,
            "efficient" => MetaMode::Efficient,
            o if o.starts_with("special:") => MetaMode::Specialist(o["special:".len()..].to_string()),
            o => return Err(format!("profile {}: meta {o}?", p.name)),
        };
        let lottery = match p.lottery.as_str() {
            "none" => LotteryMode::None,
            "spare" => LotteryMode::Spare,
            "all" => LotteryMode::All,
            o => return Err(format!("profile {}: lottery {o}?", p.name)),
        };
        let sites = match p.sites.as_str() {
            "at-home" => SiteMode::AtHome,
            "prompt" => SiteMode::Prompt,
            o => return Err(format!("profile {}: sites {o}?", p.name)),
        };
        Ok(Player { name: p.name.clone(), research, target, meta, lottery, sites, home_ai: p.home == "ai" })
    }
}
