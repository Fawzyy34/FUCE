use fuce::{game_key, parse_fling};

#[test]
fn punctuation_and_accents_match_but_editions_remain_distinct() {
    assert_eq!(game_key("Baldur’s Gate III"), game_key("Baldur's Gate III"));
    assert_eq!(game_key("Pokémon"), game_key("Pokemon"));
    assert_ne!(game_key("Dead Space"), game_key("Dead Space Remake"));
    assert_eq!(game_key("Nine Sols"), "nine sols");
}

#[test]
fn fling_accepts_only_publisher_trainer_pages() {
    let html = r#"<div class="az-listing"><ul class="az-columns">
    <a href="https://flingtrainer.com/trainer/nine-sols-trainer/"> Nine Sols Trainer </a>
    <a href="https://flingtrainer.com.evil.example/trainer/evil/">Fake Trainer</a>
    <a href="/trainer/nine-sols-trainer/">Duplicate Trainer</a>
    <a href="https://flingtrainer.com/trainer/not-a-page/file.exe">Unsafe Trainer</a>
    </ul></div><a href="/trainer/featured/">Featured Trainer</a>"#;
    assert_eq!(parse_fling(html).unwrap().len(), 1);
    assert!(
        parse_fling(r#"<h1>Maintenance</h1><a href="/trainer/featured/">Featured Trainer</a>"#)
            .is_err()
    );
}
