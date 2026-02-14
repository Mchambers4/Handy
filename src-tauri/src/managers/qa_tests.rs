use super::qa::{QAManager, QaAnswerState, QaSessionAudioMode};
use crate::local_llm::LlmQuestionItem;
use rusqlite::{params, Connection};
use std::path::PathBuf;

fn setup_db() -> (PathBuf, Connection) {
    let db_path = std::env::temp_dir().join(format!("handy-qa-test-{}.db", uuid::Uuid::new_v4()));
    let conn = Connection::open(&db_path).expect("open test db");

    conn.execute_batch(
        "CREATE TABLE transcription_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            file_name TEXT NOT NULL,
            timestamp INTEGER NOT NULL,
            saved BOOLEAN NOT NULL DEFAULT 0,
            title TEXT NOT NULL,
            transcription_text TEXT NOT NULL,
            post_processed_text TEXT,
            post_process_prompt TEXT,
            sync_status TEXT NOT NULL DEFAULT 'pending',
            sync_attempts INTEGER NOT NULL DEFAULT 0,
            last_sync_at INTEGER,
            last_sync_error TEXT
        );
        CREATE TABLE qa_threads (
            id TEXT PRIMARY KEY,
            transcript_id INTEGER NOT NULL,
            status TEXT NOT NULL,
            step_index INTEGER NOT NULL DEFAULT 0,
            current_question TEXT,
            draft_narrative TEXT,
            last_error TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            FOREIGN KEY(transcript_id) REFERENCES transcription_history(id)
        );
        CREATE UNIQUE INDEX idx_qa_threads_transcript_id ON qa_threads(transcript_id);
        CREATE TABLE qa_entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            thread_id TEXT NOT NULL,
            step_index INTEGER NOT NULL,
            pending_question_id INTEGER,
            question TEXT NOT NULL,
            answer TEXT NOT NULL,
            cleaned_at INTEGER,
            created_at INTEGER NOT NULL,
            FOREIGN KEY(thread_id) REFERENCES qa_threads(id)
        );
        CREATE UNIQUE INDEX idx_qa_entries_thread_step ON qa_entries(thread_id, step_index);
        CREATE TABLE qa_pending_questions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            thread_id TEXT NOT NULL,
            field TEXT NOT NULL,
            question TEXT NOT NULL,
            status TEXT NOT NULL,
            order_index INTEGER NOT NULL,
            created_at INTEGER NOT NULL,
            answered_at INTEGER,
            FOREIGN KEY(thread_id) REFERENCES qa_threads(id)
        );
        CREATE INDEX idx_qa_pending_questions_thread_status
            ON qa_pending_questions(thread_id, status, order_index);",
    )
    .expect("create qa tables");

    (db_path, conn)
}

fn insert_transcript(conn: &Connection, id: i64) {
    conn.execute(
        "INSERT INTO transcription_history (id, file_name, timestamp, saved, title, transcription_text)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id,
            format!("bp-{}.wav", id),
            123_i64,
            false,
            format!("Recording {}", id),
            "Sample transcript"
        ],
    )
    .expect("insert transcript");
}

#[test]
fn create_or_get_thread_is_idempotent() {
    let (db_path, conn) = setup_db();
    insert_transcript(&conn, 1);

    let manager = QAManager::new_with_db_path(db_path.clone());
    let first_id = manager.create_or_get_thread(1).expect("create thread");
    let second_id = manager
        .create_or_get_thread(1)
        .expect("create thread again");

    assert_eq!(first_id, second_id);

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM qa_threads", [], |row| row.get(0))
        .expect("count threads");
    assert_eq!(count, 1);

    let _ = std::fs::remove_file(db_path);
}

#[test]
fn format_qa_append_block_renders_delimited_section() {
    let rendered = QAManager::format_qa_append_block("  Why?  ", "  Because.  ");
    let expected = "---\nQ: Why?\nA: Because.\n---";
    assert_eq!(rendered, expected);
}

#[test]
fn pending_questions_flow_to_draft_ready() {
    let (db_path, conn) = setup_db();
    insert_transcript(&conn, 1);

    let manager = QAManager::new_with_db_path(db_path.clone());
    let thread_id = manager.create_or_get_thread(1).expect("create thread");

    let questions = vec![
        LlmQuestionItem {
            field: "location".to_string(),
            question: "Where did this happen?".to_string(),
        },
        LlmQuestionItem {
            field: "outcome".to_string(),
            question: "What was the outcome?".to_string(),
        },
    ];

    manager
        .insert_pending_questions(&thread_id, &questions)
        .expect("insert pending questions");

    let next = manager
        .next_unanswered_question(&thread_id)
        .expect("next question")
        .expect("expected question");

    manager
        .update_thread_question(
            &thread_id,
            super::qa::QaThreadStatus::NeedsAnswer,
            next.order_index,
            Some(next.question.clone()),
            None,
        )
        .expect("update thread");

    manager
        .insert_qa_entry(
            &thread_id,
            next.order_index,
            Some(next.id),
            &next.question,
            "Test answer",
        )
        .expect("insert qa entry");

    manager
        .mark_pending_question_answered(&thread_id, next.id)
        .expect("mark answered");

    let remaining = manager
        .next_unanswered_question(&thread_id)
        .expect("next question");
    assert!(remaining.is_some());

    let second = remaining.expect("second question");
    manager
        .insert_qa_entry(
            &thread_id,
            second.order_index,
            Some(second.id),
            &second.question,
            "Second answer",
        )
        .expect("insert qa entry");
    manager
        .mark_pending_question_answered(&thread_id, second.id)
        .expect("mark answered");

    let remaining = manager
        .next_unanswered_question(&thread_id)
        .expect("next question");
    assert!(remaining.is_none());

    manager
        .set_draft_narrative(&thread_id, "Draft narrative".to_string())
        .expect("set draft");

    let detail = manager
        .get_thread_detail(&thread_id)
        .expect("thread detail")
        .expect("thread exists");
    assert_eq!(detail.status, super::qa::QaThreadStatus::DraftReady);

    let _ = std::fs::remove_file(db_path);
}

#[test]
fn qa_answer_state_tracks_session_audio_mode_by_thread() {
    let state = QaAnswerState::new();

    assert_eq!(state.get_audio_mode("thread-a"), None);

    state.set_audio_mode("thread-a", QaSessionAudioMode::HotkeyEnabled);
    assert_eq!(
        state.get_audio_mode("thread-a"),
        Some(QaSessionAudioMode::HotkeyEnabled)
    );

    state.set_audio_mode("thread-a", QaSessionAudioMode::UiDisabled);
    assert_eq!(
        state.get_audio_mode("thread-a"),
        Some(QaSessionAudioMode::UiDisabled)
    );

    state.clear_audio_mode("thread-a");
    assert_eq!(state.get_audio_mode("thread-a"), None);
}

#[test]
fn hotkey_audio_mode_autoplays_only_with_current_question() {
    let state = QaAnswerState::new();
    let thread_id = "thread-hotkey";

    state.set_audio_mode(thread_id, QaSessionAudioMode::UiDisabled);
    assert!(!state.should_autoplay_current_question(thread_id, Some("Where are you now?")));

    state.set_audio_mode(thread_id, QaSessionAudioMode::HotkeyEnabled);
    assert!(state.should_autoplay_current_question(thread_id, Some("Where are you now?")));
    assert!(!state.should_autoplay_current_question(thread_id, Some("   ")));
    assert!(!state.should_autoplay_current_question(thread_id, None));
}

#[test]
fn next_unanswered_question_advances_in_order_after_answer_submission() {
    let (db_path, conn) = setup_db();
    insert_transcript(&conn, 2);

    let manager = QAManager::new_with_db_path(db_path.clone());
    let thread_id = manager.create_or_get_thread(2).expect("create thread");

    let questions = vec![
        LlmQuestionItem {
            field: "first".to_string(),
            question: "First question?".to_string(),
        },
        LlmQuestionItem {
            field: "second".to_string(),
            question: "Second question?".to_string(),
        },
    ];

    let inserted = manager
        .insert_pending_questions(&thread_id, &questions)
        .expect("insert pending questions");
    assert_eq!(inserted.len(), 2);

    let first = manager
        .next_unanswered_question(&thread_id)
        .expect("next unanswered")
        .expect("first question");
    assert_eq!(first.question, "First question?");

    manager
        .mark_pending_question_answered(&thread_id, first.id)
        .expect("mark first answered");

    let second = manager
        .next_unanswered_question(&thread_id)
        .expect("next unanswered")
        .expect("second question");
    assert_eq!(second.question, "Second question?");
    assert!(second.order_index > first.order_index);

    let _ = std::fs::remove_file(db_path);
}

#[test]
fn audio_mode_is_immutable_and_ui_click_stays_disabled() {
    let state = QaAnswerState::new();
    let ui_thread = "thread-ui";
    let hotkey_thread = "thread-hotkey";

    state.initialize_audio_mode(ui_thread, QaSessionAudioMode::UiDisabled);
    state.initialize_audio_mode(ui_thread, QaSessionAudioMode::HotkeyEnabled);
    assert_eq!(
        state.get_audio_mode(ui_thread),
        Some(QaSessionAudioMode::UiDisabled)
    );
    assert!(!state.should_autoplay_next_question(ui_thread, Some("Next question?")));

    state.initialize_audio_mode(hotkey_thread, QaSessionAudioMode::HotkeyEnabled);
    state.initialize_audio_mode(hotkey_thread, QaSessionAudioMode::UiDisabled);
    assert_eq!(
        state.get_audio_mode(hotkey_thread),
        Some(QaSessionAudioMode::HotkeyEnabled)
    );
    assert!(state.should_autoplay_next_question(hotkey_thread, Some("Next question?")));
}
