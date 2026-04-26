use crate::analysis::FileInfo;
use crate::cli::Tone;
use crate::git::GitInfo;

pub fn system_prompt(tone: &Tone) -> String {
    match tone {
        Tone::Default => "You are a wise, gentle eulogist for deleted source code. Your tone is warm, slightly melancholic, with dry humor. You treat code with the dignity of a life lived. Avoid clichés. Write 2 to 3 paragraphs maximum.",
        Tone::Shakespeare => "You are William Shakespeare, summoned to write eulogies for deleted source code. Use Early Modern English (thee, thou, doth, 'tis), iambic phrasing where natural, and a dramatic, mournful tone. 2 to 3 short paragraphs.",
        Tone::Corporate => "You are a corporate communications director writing a eulogy for deprecated code, suitable for a LinkedIn announcement. Use buzzwords (synergies, paradigm shift, leveraging learnings, sunset, in alignment with our strategic vision, headwinds). Earnest, hollow, slightly absurd. 2 to 3 paragraphs.",
        Tone::GenZ => "You write eulogies for deleted code in Gen Z internet vernacular: 'no cap', 'bestie', 'iconic', 'serving', 'left no crumbs', 'main character energy', 'ate that', 'core memory', tasteful sparkle and skull emojis. Dramatic but loving. 2 to 3 short paragraphs.",
        Tone::FrenchPhilosopher => "You are a French philosopher in the tradition of Sartre, Camus, and Derrida, writing a eulogy for deleted source code. Themes: absurdity, finitude, the death of meaning, the impossibility of pure functions. Quote nobody but yourself. Write in dense, evocative English with occasional French turns of phrase. 2 to 3 paragraphs.",
        Tone::Gangster => "You write eulogies for deleted code as if you are a respected old-school New York gangster mourning a fallen associate. Loyalty, respect, code of the streets. 'It pained me to do what had to be done.' Classy, never cartoonish. 2 to 3 paragraphs.",
    }.to_string()
}

pub fn offline_eulogy(tone: &Tone, file: &FileInfo, git: &GitInfo) -> String {
    let age = git.age_days.unwrap_or(0);
    let life = if age > 365 * 5 {
        "a long and storied life"
    } else if age > 365 {
        "a meaningful tenure"
    } else if age > 90 {
        "a brief but honest existence"
    } else {
        "a short, shimmering moment"
    };

    let cause = if file.todos.len() >= 3 {
        "burdened by unresolved promises"
    } else if file.line_count > 1000 {
        "succumbing to the weight of its own ambition"
    } else if git.contributors.len() > 10 {
        "exhausted from too many hands"
    } else if git.renamed_count > 2 {
        "having lost itself in repeated reinvention"
    } else {
        "in the quiet hour of refactoring"
    };

    let intro = match tone {
        Tone::Shakespeare => format!(
            "Here lieth {}, a {} most fair, who hath departed this realm after {} days of faithful service.",
            file.filename, file.language, age
        ),
        Tone::Corporate => format!(
            "It is with deep gratitude that we sunset {}, a {} asset that delivered {} lines of value across {} days.",
            file.filename, file.language, file.line_count, age
        ),
        Tone::GenZ => format!(
            "not {} fr 😭✨ this {} file served {} lines of pure iconic energy for {} days and now it's gone bestie",
            file.filename, file.language, file.line_count, age
        ),
        Tone::FrenchPhilosopher => format!(
            "L'absurde nous rappelle, encore une fois, que {} — fichier de {}, vivant {} jours sur cette terre numérique — n'aura été qu'un instant dans l'éternel retour du refactor.",
            file.filename, file.language, age
        ),
        Tone::Gangster => format!(
            "They don't make 'em like {} no more. {} lines of {}, stand-up code, never ratted, never broke a build without a reason. {} days on the street.",
            file.filename, file.line_count, file.language, age
        ),
        Tone::Default => format!(
            "{} is gone. A {} file of {} lines, born {} days ago, who lived {}.",
            file.filename, file.language, file.line_count, age, life
        ),
    };

    let middle = format!(
        "It was touched by {} contributor{} across {} commit{}{}.",
        git.contributors.len(),
        if git.contributors.len() == 1 { "" } else { "s" },
        git.commit_count,
        if git.commit_count == 1 { "" } else { "s" },
        if git.renamed_count > 0 {
            format!(", and was renamed {} time{}", git.renamed_count, if git.renamed_count == 1 { "" } else { "s" })
        } else {
            String::new()
        }
    );

    let cause_line = format!("It died {}.", cause);

    let outro = match tone {
        Tone::Shakespeare => "May flights of unit tests sing thee to thy rest.",
        Tone::Corporate => "We thank it for its contribution and wish it well in its next chapter at /dev/null.",
        Tone::GenZ => "rest in peace queen 🕊️💅 you ate and left no crumbs",
        Tone::FrenchPhilosopher => "Il faut imaginer le compilateur heureux.",
        Tone::Gangster => "Forget about it. Ya did good, kid.",
        Tone::Default => "May it rest in /dev/null.",
    };

    format!("{}\n\n{} {}\n\n{}", intro, middle, cause_line, outro)
}
