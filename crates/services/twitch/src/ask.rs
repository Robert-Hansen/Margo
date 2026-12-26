//! Polls and predictions: those that run, and the questions that wait to be asked.
use super::*;

/// How many answers a poll of Twitch has, and how long one may be.
pub const ANSWERS: std::ops::RangeInclusive<usize> = 2..=5;
pub const ANSWER: usize = 25;
/// The longest question of a prediction. A poll takes more.
pub const TITLE: usize = 45;
/// How many questions a widget keeps.
pub const SAVED: usize = 8;

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub id: String,
    pub title: String,
    /// Votes of a poll, or points of a prediction.
    pub count: u64,
}

/// How much of everything one has, from 0 to 1.
pub fn share(all: &[Choice], count: u64) -> f32 {
    let sum: u64 = all.iter().map(|c| c.count).sum();
    if sum == 0 {
        0.
    } else {
        count as f32 / sum as f32
    }
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Poll {
    pub id: String,
    pub title: String,
    pub choices: Vec<Choice>,
    pub until: i64,
    /// Whether it is over and only shows how it went.
    pub done: bool,
}

impl Poll {
    pub fn votes(&self) -> u64 {
        self.choices.iter().map(|c| c.count).sum()
    }

    /// Whether no other choice has more votes.
    pub fn leads(&self, c: &Choice) -> bool {
        c.count > 0 && self.choices.iter().all(|o| o.count <= c.count)
    }
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Prediction {
    pub id: String,
    pub title: String,
    pub choices: Vec<Choice>,
    /// When the last points can be placed.
    pub until: i64,
    /// Nobody can place points any more.
    pub locked: bool,
    /// The outcome that was right, once it is over. Empty after a refund.
    pub right: Option<String>,
}

impl Prediction {
    pub fn closed(&self) -> bool {
        self.locked || self.until <= now()
    }
}

/// A question that a widget keeps, to ask it with one touch.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Question {
    pub title: String,
    pub answers: Vec<String>,
    /// Viewers place points on what will happen. Otherwise they vote.
    pub predict: bool,
    pub seconds: u64,
}

impl Question {
    /// Whether Twitch would take it.
    pub fn fits(&self) -> bool {
        let short = |t: &str, most| (1..=most).contains(&t.trim().chars().count());
        short(&self.title, TITLE)
            && ANSWERS.contains(&self.answers.len())
            && self.answers.iter().all(|a| short(a, ANSWER))
            && (15..=1800).contains(&self.seconds)
    }
}

/// A question or message while it is written in the settings.
#[derive(Clone, Default)]
pub struct Form {
    pub message: rune::TextEdit,
    pub title: rune::TextEdit,
    /// All of them, with commas between.
    pub answers: rune::TextEdit,
    pub predict: bool,
    pub minutes: u64,
}

impl Form {
    pub fn read(&self) -> Question {
        let answers = self.answers.text.split(',').map(str::trim);
        Question {
            title: self.title.text.trim().into(),
            answers: answers.filter(|a| !a.is_empty()).map(Into::into).collect(),
            predict: self.predict,
            seconds: self.minutes.max(1) * 60,
        }
    }
}

/// The questions of a new widget.
pub fn first_questions() -> Vec<Question> {
    let ask = |title: &str, predict, seconds| Question {
        title: title.into(),
        answers: vec![t!("twitch-yes").into(), t!("twitch-no").into()],
        predict,
        seconds,
    };
    vec![
        ask(t!("twitch-ask-more"), false, 120),
        ask(t!("twitch-ask-manage"), true, 300),
    ]
}

/// The questions that a widget keeps, from its settings.
pub fn questions(saved: &str) -> Vec<Question> {
    serde_json::from_str(saved).unwrap_or_else(|_| first_questions())
}

pub fn saved(questions: &[Question]) -> String {
    serde_json::to_string(questions).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_are_kept() {
        let first = questions("");
        assert!(first.len() == 2 && first.iter().all(Question::fits));
        assert_eq!(questions(&saved(&first[1..])), first[1..]);
        assert!(questions(&saved(&[])).is_empty());
    }

    #[test]
    fn twitch_would_refuse_these() {
        let good = first_questions().remove(0);
        for (title, answers) in [
            (" ".to_owned(), good.answers.clone()),
            ("x".repeat(TITLE + 1), good.answers.clone()),
            (good.title.clone(), vec!["One".into()]),
            (
                good.title.clone(),
                vec!["x".repeat(ANSWER + 1), "No".into()],
            ),
        ] {
            let bad = Question {
                title,
                answers,
                ..good.clone()
            };
            assert!(!bad.fits(), "{bad:?}");
        }
    }

    #[test]
    fn shares_add_up() {
        let poll = Twitch::sample().poll.unwrap();
        let shares = poll.choices.iter().map(|c| share(&poll.choices, c.count));
        assert!((shares.sum::<f32>() - 1.).abs() < 0.001);
        assert_eq!(poll.choices.iter().filter(|c| poll.leads(c)).count(), 1);
        assert_eq!(share(&[Choice::default()], 0), 0.);
    }
}
