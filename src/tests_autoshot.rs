// 자동 촬영 모드의 순수 함수 테스트: 인자 파싱, 목록 파싱, 동작 토큰, 파일 이름, 실제 목록 파일.
use crate::autoshot::*;
use std::collections::HashSet;

fn sv(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn args_without_flag_is_none() {
    assert_eq!(parse_args(&sv(&["horror_proto"])), None);
    assert_eq!(parse_args(&sv(&["horror_proto", "--other", "out"])), None);
}

#[test]
fn args_with_folder_use_default_list() {
    let a = parse_args(&sv(&["horror_proto", "--autoshot", "out"])).unwrap();
    assert_eq!(a.out_dir, "out");
    assert_eq!(a.list_path, DEFAULT_LIST);
}

#[test]
fn args_with_folder_and_list() {
    let a = parse_args(&sv(&["horror_proto", "--autoshot", "out", "mylist.txt"])).unwrap();
    assert_eq!(a.out_dir, "out");
    assert_eq!(a.list_path, "mylist.txt");
}

#[test]
fn args_missing_folder_is_none() {
    assert_eq!(parse_args(&sv(&["horror_proto", "--autoshot"])), None);
    assert_eq!(parse_args(&sv(&["horror_proto", "--autoshot", "--x"])), None);
}

#[test]
fn file_name_is_two_digits_and_png() {
    assert_eq!(file_name(0, "title"), "01_title.png");
    assert_eq!(file_name(11, "phone_log"), "12_phone_log.png");
}

#[test]
fn line_with_all_fields_parses() {
    let s = parse_line("sp|play|lobby|20.5|8.5|90|-10|3|2|180|seq=sp_b1_flood spill=2.5 dread=0.5 phone=camera inspect=read.lobby.security_log").unwrap();
    assert_eq!(s.name, "sp");
    assert_eq!(s.screen, ScreenKind::Play);
    assert_eq!(s.map, "lobby");
    assert_eq!(s.x, 20.5);
    assert_eq!(s.z, 8.5);
    assert_eq!(s.yaw, 90.0);
    assert_eq!(s.pitch, -10.0);
    assert_eq!(s.day, 3);
    assert_eq!(s.loops, 2);
    assert_eq!(s.frames, 180);
    assert_eq!(s.acts.len(), 5);
    assert_eq!(s.acts[0], Act::Seq("sp_b1_flood".to_string()));
    assert_eq!(s.acts[1], Act::Spill(2.5));
    assert_eq!(s.acts[2], Act::Dread(0.5));
    assert_eq!(s.acts[3], Act::Phone(Some("camera".to_string())));
    assert_eq!(s.acts[4], Act::Inspect("read.lobby.security_log".to_string()));
}

#[test]
fn line_without_action_column_parses() {
    let s = parse_line("title|title|house|4.5|2.5|0|0|1|0|30").unwrap();
    assert_eq!(s.screen, ScreenKind::Title);
    assert!(s.acts.is_empty());
}

#[test]
fn line_with_empty_action_column_parses() {
    let s = parse_line("title|title|house|4.5|2.5|0|0|1|0|30|").unwrap();
    assert!(s.acts.is_empty());
}

#[test]
fn bad_lines_are_rejected() {
    assert!(parse_line("a|nope|house|1|1|0|0|1|0|30|").is_err());
    assert!(parse_line("a|play|moon|1|1|0|0|1|0|30|").is_err());
    assert!(parse_line("a|play|house|1|1|0|0|6|0|30|").is_err());
    assert!(parse_line("a|play|house|1|1|0|0|0|0|30|").is_err());
    assert!(parse_line("a|play|house|1|1|0|0|1|0|0|").is_err());
    assert!(parse_line("a|play|house|x|1|0|0|1|0|30|").is_err());
    assert!(parse_line("a|play|house|1|1|0|0|1|0|30|bogus").is_err());
    assert!(parse_line("a|play|house|1|1|0|0|1|0").is_err());
    assert!(parse_line("a b|play|house|1|1|0|0|1|0|30|").is_err());
}

#[test]
fn action_tokens_parse_and_reject() {
    assert_eq!(parse_acts("").unwrap(), Vec::<Act>::new());
    assert_eq!(parse_acts("phone").unwrap(), vec![Act::Phone(None)]);
    assert_eq!(parse_acts("spill=-1").unwrap(), vec![Act::Spill(0.0)]);
    assert_eq!(parse_acts("dread=3").unwrap(), vec![Act::Dread(1.0)]);
    assert!(parse_acts("phone=mail").is_err());
    assert!(parse_acts("seq=unknown").is_err());
    assert!(parse_acts("inspect=").is_err());
    assert!(parse_acts("spill=abc").is_err());
}

#[test]
fn list_skips_blank_and_comment_lines() {
    let t = "# 머리말\n\n  \nt1|title|house|1|1|0|0|1|0|30|\n# 끝\n";
    let (shots, errs) = parse_list(t);
    assert_eq!(shots.len(), 1);
    assert!(errs.is_empty());
}

#[test]
fn list_reports_bad_line_with_number_and_keeps_the_rest() {
    let t = "t1|title|house|1|1|0|0|1|0|30|\nbad|nope|house|1|1|0|0|1|0|30|\nt3|title|house|1|1|0|0|1|0|30|\n";
    let (shots, errs) = parse_list(t);
    assert_eq!(shots.len(), 2);
    assert_eq!(errs.len(), 1);
    assert!(errs[0].starts_with("2줄"));
}

#[test]
fn shipped_list_parses_clean_with_enough_scenes() {
    let (shots, errs) = parse_list(include_str!("../data/autoshot2.txt"));
    assert!(errs.is_empty(), "목록 오류: {:?}", errs);
    assert!(shots.len() >= 60, "장면 수 {}", shots.len());
}

#[test]
fn shipped_list_names_are_unique() {
    let (shots, _) = parse_list(include_str!("../data/autoshot2.txt"));
    let names: HashSet<String> = shots.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names.len(), shots.len());
}
