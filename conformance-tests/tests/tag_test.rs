use bladeink::{story::Story, story::error::StoryError};
use bladeink_compiler::Compiler;

mod common;

#[test]
fn tags_test() -> Result<(), StoryError> {
    let ink_source = common::get_file_string("inkfiles/tags/tags.ink").unwrap();
    let json_string = Compiler::new().compile(&ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    let global_tags = story.get_global_tags()?;
    assert_eq!(2, global_tags.len());
    assert_eq!("author: Joe", global_tags[0]);
    assert_eq!("title: My Great Story", global_tags[1]);

    assert_eq!("This is the content\n", story.cont()?);

    let current_tags = story.get_current_tags()?;
    assert_eq!(2, current_tags.len());
    assert_eq!("author: Joe", current_tags[0]);
    assert_eq!("title: My Great Story", current_tags[1]);

    let current_tags = story.tags_for_content_at_path("knot")?;
    assert_eq!(1, current_tags.len());
    assert_eq!("knot tag", current_tags[0]);

    let current_tags = story.tags_for_content_at_path("knot.stitch")?;
    assert_eq!(1, current_tags.len());
    assert_eq!("stitch tag", current_tags[0]);

    story.choose_path_string("knot", false, None)?;
    assert_eq!("Knot content\n", story.cont()?);
    let current_tags = story.get_current_tags()?;
    assert_eq!(1, current_tags.len());
    assert_eq!("knot tag", current_tags[0]);

    assert_eq!("", story.cont()?);
    let current_tags = story.get_current_tags()?;
    assert_eq!("end of knot tag", current_tags[0]);

    Ok(())
}

#[test]
fn tags_in_lines_test() -> Result<(), StoryError> {
    let ink_source = common::get_file_string("inkfiles/tags/tagsInLines.ink").unwrap();
    let json_string = Compiler::new().compile(&ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    assert_eq!("í\n", story.cont()?);
    assert_eq!("a\n", story.cont()?);

    Ok(())
}

#[test]
fn tags_in_choice_test() -> Result<(), StoryError> {
    let ink_source = common::get_file_string("inkfiles/tags/tagsInChoice.ink").unwrap();
    let json_string = Compiler::new().compile(&ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    story.cont()?;
    let current_tags = story.get_current_tags()?;
    assert_eq!(0, current_tags.len());
    assert_eq!(1, story.get_current_choices().len());
    assert_eq!(2, story.get_current_choices()[0].tags.len());
    assert_eq!("one", story.get_current_choices()[0].tags[0]);
    assert_eq!("two", story.get_current_choices()[0].tags[1]);

    story.choose_choice_index(0)?;

    assert_eq!("one three", story.cont()?);
    let current_tags = story.get_current_tags()?;
    assert_eq!(2, current_tags.len());
    assert_eq!("one", current_tags[0]);
    assert_eq!("three", current_tags[1]);

    Ok(())
}

#[test]
fn tags_in_choice_dynamic_content_test() -> Result<(), StoryError> {
    let ink_source = common::get_file_string("inkfiles/tags/tagsInChoiceDynamic.ink").unwrap();
    let json_string = Compiler::new().compile(&ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    story.cont()?; // Avanzar una vez
    let current_tags = story.get_current_tags()?;
    assert_eq!(0, current_tags.len());

    let choices = story.get_current_choices();
    assert_eq!(3, choices.len());

    assert_eq!(1, choices[0].tags.len());
    assert_eq!("tag Name", choices[0].tags[0]);

    assert_eq!(1, choices[1].tags.len());
    assert_eq!("tag 1 Name 2 3 4", choices[1].tags[0]);

    assert_eq!(1, choices[2].tags.len());
    assert_eq!("Name tag 1 2 3 4", choices[2].tags[0]);

    Ok(())
}

#[test]
fn tags_dynamic_content_test() -> Result<(), StoryError> {
    let ink_source = common::get_file_string("inkfiles/tags/tagsDynamicContent.ink").unwrap();
    let json_string = Compiler::new().compile(&ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    assert_eq!("tag\n", story.cont()?);
    let current_tags = story.get_current_tags()?;
    assert_eq!(1, current_tags.len());
    assert_eq!("pic8red.jpg", current_tags[0]);

    Ok(())
}

// TestTagsInSeq (Tests.cs)
#[test]
fn tags_in_seq_test() -> Result<(), StoryError> {
    let ink = r#"
-> knot -> knot ->
== knot
A {red #red|white #white|blue #blue|green #green} sequence.
->->
"#;
    let json = Compiler::new().compile(ink).unwrap();
    let mut story = Story::new(&json)?;

    assert_eq!("A red sequence.\n", story.cont()?);
    let tags = story.get_current_tags()?;
    assert_eq!(vec!["red".to_string()], tags);

    assert_eq!("A white sequence.\n", story.cont()?);
    let tags = story.get_current_tags()?;
    assert_eq!(vec!["white".to_string()], tags);

    Ok(())
}

#[test]
fn escaped_characters_in_tags_test() -> Result<(), StoryError> {
    let ink_source = r#"
# show \{ "x": 1 \} \# not a tag
Hi # first \{ a: 1 \} # second
* [Pick \{ me \} # choice \{ 1 \}] Done
-> END
"#;
    let json_string = Compiler::new().compile(ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    assert_eq!("Hi\n", story.cont()?);
    assert_eq!(
        vec![r#"show { "x": 1 } # not a tag"#, "first { a: 1 }", "second"],
        story.get_current_tags()?
    );

    let choices = story.get_current_choices();
    assert_eq!("Pick { me }", choices[0].text);
    assert_eq!(vec!["choice { 1 }"], choices[0].tags);

    Ok(())
}

#[test]
fn escaped_braces_in_string_literal_test() -> Result<(), StoryError> {
    let ink_source = "VAR v = 1\n~ v = \"a \\{ b \\}\"\n{v}\n-> END\n";
    let json_string = Compiler::new().compile(ink_source).unwrap();
    let mut story = Story::new(&json_string)?;

    assert_eq!("a { b }\n", story.cont()?);

    Ok(())
}
