//! Real keyboard and pointer events exercise the composed native surfaces.

use std::sync::{Arc, Mutex};

use iced::advanced::widget::{Id, Operation};
use iced::keyboard::{self, key};
use iced::{Element, Event, Point, Rectangle, Size};

use crate::icon::Icon;
use crate::snapshot::{Input, Snapshot};

use super::*;

struct FindText {
    label: &'static str,
    position: Arc<Mutex<Option<Point>>>,
}
impl Operation for FindText {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }
    fn text(&mut self, _: Option<&Id>, bounds: Rectangle, text: &str) {
        if text == self.label {
            *self.position.lock().unwrap() = Some(bounds.center());
        }
    }
}
fn find<Message>(
    snapshot: &mut Snapshot,
    view: Element<'_, Message>,
    label: &'static str,
) -> Point {
    let position = Arc::new(Mutex::new(None));
    snapshot.operate(
        view,
        Box::new(FindText {
            label,
            position: position.clone(),
        }),
    );
    position.lock().unwrap().expect(label)
}
fn enter(modifiers: keyboard::Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(key::Named::Enter),
        modified_key: keyboard::Key::Named(key::Named::Enter),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

#[derive(Default)]
struct AiState {
    conversation: Conversation,
    sent: Vec<AiRequest>,
    stopped: Vec<u64>,
}
fn prompt_view(state: &AiState) -> Element<'_, AiEvent> {
    AiPrompt::new(&state.conversation.prompt, |e| e)
        .busy(state.conversation.pending().is_some())
        .into()
}
fn ai_update(state: &mut AiState, event: AiEvent) {
    match state.conversation.update(event) {
        Some(AiAction::Send(request)) => state.sent.push(request),
        Some(AiAction::Stop(id)) => state.stopped.push(id),
        _ => {}
    }
}

#[test]
fn narrow_prompt_sends_multiline_text_and_stops_without_losing_the_next_draft() {
    let mut snapshot = Snapshot::software(Size::new(420.0, 230.0)).unwrap();
    let mut state = AiState::default();
    snapshot.input(
        &mut state,
        prompt_view,
        &mut ai_update,
        Input::Click(Point::new(40.0, 24.0)),
    );
    snapshot.input(
        &mut state,
        prompt_view,
        &mut ai_update,
        Input::Type("Çizimi incele 🦀".into()),
    );
    snapshot.step(
        &mut state,
        prompt_view,
        &mut ai_update,
        &[enter(keyboard::Modifiers::SHIFT)],
    );
    snapshot.input(
        &mut state,
        prompt_view,
        &mut ai_update,
        Input::Type("Alanları hesapla".into()),
    );
    snapshot.input(
        &mut state,
        prompt_view,
        &mut ai_update,
        Input::Key(key::Named::Enter),
    );
    assert_eq!(state.sent.len(), 1);
    assert_eq!(state.sent[0].prompt, "Çizimi incele 🦀\nAlanları hesapla");
    snapshot.input(
        &mut state,
        prompt_view,
        &mut ai_update,
        Input::Type("Sonraki taslak".into()),
    );
    snapshot.input(
        &mut state,
        prompt_view,
        &mut ai_update,
        Input::Key(key::Named::Enter),
    );
    assert_eq!(state.sent.len(), 1);
    let stop = find(&mut snapshot, prompt_view(&state), "Durdur");
    assert!(stop.x < 420.0 && stop.y < 230.0);
    snapshot.input(&mut state, prompt_view, &mut ai_update, Input::Click(stop));
    assert_eq!(state.stopped, [state.sent[0].id]);
    assert!(
        state
            .conversation
            .prompt
            .content
            .text()
            .contains("Sonraki taslak")
    );
}

struct QuestionState {
    question: Question,
    answers: Vec<Answer>,
}
fn question_view(state: &QuestionState) -> Element<'_, QuestionEvent> {
    AiQuestion::new(&state.question, |event| event).into()
}
fn question_update(state: &mut QuestionState, event: QuestionEvent) {
    if let Some(answer) = state.question.update(event) {
        state.answers.push(answer);
    }
}

#[test]
fn clicking_a_recommended_option_does_not_submit_the_question() {
    let mut snapshot = Snapshot::software(Size::new(420.0, 380.0)).unwrap();
    let mut state = QuestionState {
        question: Question::new(9, "Hangi katman?")
            .option(AnswerOption::new("Parseller", "Seçili katmanı incele.").recommended()),
        answers: Vec::new(),
    };
    snapshot.settle(&mut state, question_view, &mut question_update);
    let option = find(&mut snapshot, question_view(&state), "Parseller");
    snapshot.input(
        &mut state,
        question_view,
        &mut question_update,
        Input::Click(option),
    );
    assert!(state.answers.is_empty());
    assert_eq!(state.question.selected, [0]);
    let submit = find(&mut snapshot, question_view(&state), "Yanıtı gönder");
    snapshot.input(
        &mut state,
        question_view,
        &mut question_update,
        Input::Click(submit),
    );
    assert_eq!(state.answers.len(), 1);
    assert_eq!(state.answers[0].choices, [0]);
    snapshot.input(
        &mut state,
        question_view,
        &mut question_update,
        Input::Click(submit),
    );
    assert_eq!(state.answers.len(), 1);
}

struct ScrollPosition {
    result: Arc<Mutex<(Rectangle, f32, f32)>>,
}
impl Operation for ScrollPosition {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }
    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        translation: iced::Vector,
        _: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&Id::new("conversation-output")) {
            *self.result.lock().unwrap() = (
                bounds,
                translation.y,
                (content.height - bounds.height).max(0.0),
            );
        }
    }
}
fn conversation_view(state: &Conversation) -> Element<'_, AiEvent> {
    AiConversation::new(state, |event| event)
        .height(420)
        .output_id("conversation-output")
        .into()
}
fn conversation_update(state: &mut Conversation, event: AiEvent) {
    let _ = state.update(event);
}
fn scroll_position(snapshot: &mut Snapshot, state: &Conversation) -> (Rectangle, f32, f32) {
    let result = Arc::new(Mutex::new((Rectangle::default(), 0.0, 0.0)));
    snapshot.operate(
        conversation_view(state),
        Box::new(ScrollPosition {
            result: result.clone(),
        }),
    );
    *result.lock().unwrap()
}

#[test]
fn growing_content_follows_the_end_and_manual_scrolling_preserves_the_reading_position() {
    let mut snapshot = Snapshot::software(Size::new(600.0, 420.0)).unwrap();
    let mut state = Conversation::default();
    let body = "Parsel alanı ve çevresi incelendi.\n\n".repeat(20);
    state.push(MessageData::new(1, Role::Assistant, &body));
    snapshot.settle(&mut state, conversation_view, &mut conversation_update);
    let (bounds, offset, end) = scroll_position(&mut snapshot, &state);
    assert!(end > 100.0);
    assert!((offset - end).abs() < 1.0);
    assert!(state.following());
    state.push(MessageData::new(2, Role::Assistant, &body));
    snapshot.settle(&mut state, conversation_view, &mut conversation_update);
    let (_, offset, end) = scroll_position(&mut snapshot, &state);
    assert!((offset - end).abs() < 1.0);
    assert!(state.following());

    snapshot.input(
        &mut state,
        conversation_view,
        &mut conversation_update,
        Input::Scroll(bounds.center(), 4.0),
    );
    assert!(!state.following());
    let (_, reading, _) = scroll_position(&mut snapshot, &state);
    state.push(MessageData::new(3, Role::Assistant, &body));
    snapshot.settle(&mut state, conversation_view, &mut conversation_update);
    let (_, offset, _) = scroll_position(&mut snapshot, &state);
    assert!((offset - reading).abs() < 1.0);
    assert!(!state.following());

    snapshot.input(
        &mut state,
        conversation_view,
        &mut conversation_update,
        Input::Scroll(bounds.center(), -1000.0),
    );
    assert!(state.following());
    state.push(MessageData::new(4, Role::Assistant, &body));
    snapshot.settle(&mut state, conversation_view, &mut conversation_update);
    let (_, offset, end) = scroll_position(&mut snapshot, &state);
    assert!((offset - end).abs() < 1.0);
}

/// How many texts read `label` in a view.
struct CountText {
    label: String,
    count: Arc<Mutex<usize>>,
}
impl Operation for CountText {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }
    fn text(&mut self, _: Option<&Id>, _: Rectangle, text: &str) {
        if text == self.label {
            *self.count.lock().unwrap() += 1;
        }
    }
}

#[test]
fn an_approval_says_its_call_once_and_asks() {
    // 15 November 2026: an approval's details, open above its row, showed again beside Reddet and Onayla. Open, the
    // row asks; closed, the row is where the details are said.
    let mut snapshot = Snapshot::software(Size::new(520.0, 420.0)).unwrap();
    let detail = "{\n  \"finding\": 1,\n  \"mode\": \"execute\"\n}";
    let call = |expanded: bool| ToolCall {
        id: 1,
        name: "Bulguları onar · eklenti bulgusu 1 · yazma".into(),
        detail: detail.into(),
        phase: ToolPhase::Approval,
        output: String::new(),
        elapsed: None,
        expanded,
        progress: None,
    };
    let count = |snapshot: &mut Snapshot, call: &ToolCall, label: &str| {
        let count = Arc::new(Mutex::new(0));
        let view: Element<'_, AiEvent> = AiToolCall::new(call)
            .on_toggle(AiEvent::ToggleTool {
                message: 1,
                tool: 1,
            })
            .on_approve(AiEvent::ApproveTool {
                message: 1,
                tool: 1,
                approved: true,
            })
            .on_reject(AiEvent::ApproveTool {
                message: 1,
                tool: 1,
                approved: false,
            })
            .into();
        snapshot.operate(
            view,
            Box::new(CountText {
                label: label.to_owned(),
                count: count.clone(),
            }),
        );
        *count.lock().unwrap()
    };
    let open = call(true);
    assert_eq!(count(&mut snapshot, &open, detail), 1, "said once, above");
    assert_eq!(
        count(&mut snapshot, &open, super::view::APPROVAL_QUESTION),
        1,
        "the row asks"
    );
    let closed = call(false);
    assert_eq!(
        count(&mut snapshot, &closed, super::view::APPROVAL_QUESTION),
        0,
        "closed, the row says what runs"
    );
}

/// An answer's usage: its own tokens, then the conversation's with the limit the host gave (docs/adr/8056 §6); no
/// conversation line when the host does not count it.
#[test]
fn an_answer_says_its_tokens_and_the_conversations() {
    let mut snapshot = Snapshot::software(Size::new(520.0, 420.0)).unwrap();
    let answered = |conversation: Option<u64>, limit: Option<u64>| {
        let mut state = Conversation::default();
        state.prompt = PromptState::with_text("Kaç katman var?");
        let Some(AiAction::Send(request)) = state.update(AiEvent::Submit) else {
            panic!("sent");
        };
        state.append(request.id, "On üç katman var.");
        state.finish(
            request.id,
            Some(Usage {
                input_tokens: 19_529,
                cached_tokens: 0,
                output_tokens: 1_290,
                elapsed: std::time::Duration::from_millis(5_000),
                conversation,
                limit,
            }),
        );
        state
    };
    let count = |snapshot: &mut Snapshot, state: &Conversation, label: &str| {
        let count = Arc::new(Mutex::new(0));
        snapshot.operate(
            conversation_view(state),
            Box::new(CountText {
                label: label.to_owned(),
                count: count.clone(),
            }),
        );
        *count.lock().unwrap()
    };
    let limited = answered(Some(20_819), Some(200_000));
    assert_eq!(
        count(&mut snapshot, &limited, "Yanıt 1.290 token, 5.0 sn"),
        1
    );
    assert_eq!(
        count(&mut snapshot, &limited, "Sohbette 20.819 / 200.000 token"),
        1
    );
    let open = answered(Some(20_819), None);
    assert_eq!(count(&mut snapshot, &open, "Sohbette 20.819 token"), 1);
    let uncounted = answered(None, None);
    assert_eq!(count(&mut snapshot, &uncounted, "Sohbette 20.819 token"), 0);
    assert_eq!(
        count(&mut snapshot, &uncounted, "Yanıt 1.290 token, 5.0 sn"),
        1
    );
}

/// The strip over the message box in a dock's width (docs/adr/9520 §4): its words and every action whole, the actions
/// under the words when they do not fit beside them.
#[test]
fn a_narrow_strip_keeps_its_words_and_actions() {
    let mut snapshot = Snapshot::software(Size::new(312.0, 640.0)).unwrap();
    let state = Conversation::default();
    for label in [
        "2 işlem onayınızı bekliyor",
        "Hepsini reddet",
        "Hepsini onayla",
    ] {
        let count = Arc::new(Mutex::new(0));
        let view: Element<'_, AiEvent> = AiConversation::new(&state, |e| e)
            .strip(
                "2 işlem onayınızı bekliyor".to_owned(),
                vec![
                    (Icon::Close, "Hepsini reddet", AiEvent::Undo),
                    (Icon::Check, "Hepsini onayla", AiEvent::Redo),
                ],
            )
            .into();
        snapshot.operate(
            view,
            Box::new(CountText {
                label: label.to_owned(),
                count: count.clone(),
            }),
        );
        assert_eq!(*count.lock().unwrap(), 1, "{label}");
    }
}
