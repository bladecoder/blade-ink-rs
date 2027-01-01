#![allow(dead_code)]

use std::{error::Error, fs, path::Path};

use bladeink::{story::Story, story::error::StoryError};
use bladeink_compiler::Compiler;
use rand::RngExt;

pub fn next_all(story: &mut Story, text: &mut Vec<String>) -> Result<(), StoryError> {
    while story.can_continue() {
        let line = story.cont()?;
        print!("{line}");

        if !line.trim().is_empty() {
            text.push(line.trim().to_string());
        }
    }

    if story.has_error() {
        panic!("{}", join_text(story.get_current_errors()));
    }

    Ok(())
}

/// Play `ink`, taking `choices` in turn, and return everything the player sees: text, tags
/// (`# tag`) and choices (`* first / second`).
pub fn transcript(ink: &str, choices: &[usize]) -> Result<String, StoryError> {
    let mut story = Story::new(&Compiler::new().compile(ink).unwrap())?;
    let mut out = String::new();
    let mut choices = choices.iter();

    loop {
        while story.can_continue() {
            out.push_str(&story.cont()?);
            for tag in story.get_current_tags()? {
                out.push_str(&format!("# {tag}\n"));
            }
        }
        assert!(!story.has_error(), "{:?}", story.get_current_errors());

        let texts: Vec<String> = story
            .get_current_choices()
            .iter()
            .map(|choice| choice.text.clone())
            .collect();
        if !texts.is_empty() {
            out.push_str(&format!("* {}\n", texts.join(" / ")));
        }
        match choices.next() {
            Some(index) => story.choose_choice_index(*index)?,
            None => return Ok(out),
        }
    }
}

pub fn join_text(text: &[String]) -> String {
    let mut sb = String::new();

    for s in text {
        sb.push_str(s);
    }

    sb
}

pub fn run_story(
    filename: &str,
    choice_list: Option<Vec<usize>>,
    errors: &mut Vec<String>,
) -> Result<Vec<String>, StoryError> {
    // 1) Load story
    let json = if filename.ends_with(".ink") {
        let ink = get_file_string(filename).unwrap();
        Compiler::new().compile(&ink).unwrap()
    } else {
        get_json_string(filename).unwrap()
    };

    let mut story = Story::new(&json)?;

    let mut text = Vec::new();

    let mut choice_list_index = 0;

    let mut rng = rand::rng();

    while story.can_continue() || !story.get_current_choices().is_empty() {
        println!("{}", story.build_string_of_hierarchy());

        // 2) Game content, line by line
        while story.can_continue() {
            let line = story.cont()?;
            print!("{}", line);
            text.push(line);
        }

        if story.has_error() {
            for error_msg in story.get_current_errors() {
                println!("{}", error_msg);
                errors.push(error_msg.to_string());
            }
        }

        // 3) Display story.current_choices list, allow player to choose one
        let current_choices = story.get_current_choices();
        if !current_choices.is_empty() {
            let len = current_choices.len();

            for choice in current_choices {
                println!("{}", choice.text);
                text.push(format!("{}\n", choice.text));
            }

            if let Some(choice_list) = &choice_list {
                if choice_list_index < choice_list.len() {
                    story.choose_choice_index(choice_list[choice_list_index])?;
                    choice_list_index += 1;
                } else {
                    let random_choice_index = rng.random_range(0..len);
                    story.choose_choice_index(random_choice_index)?;
                }
            } else {
                let random_choice_index = rng.random_range(0..len);
                story.choose_choice_index(random_choice_index)?;
            }
        }
    }

    Ok(text)
}

pub fn get_file_string(filename: &str) -> Result<String, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(filename);

    let content = fs::read_to_string(path)?;
    Ok(content)
}

pub fn get_json_string(filename: &str) -> Result<String, Box<dyn Error>> {
    get_file_string(filename)
}

pub fn is_ended(story: &Story) -> bool {
    !story.can_continue() && story.get_current_choices().is_empty()
}
