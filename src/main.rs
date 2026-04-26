use std::path::{Path, PathBuf};
use std::sync::Arc;
// This edit was made using my editor
// That's crazy
use iced::widget::{Space, button};
use iced::widget::{column, container, row, space::horizontal, text, text_editor, tooltip};
use iced::{Element, Font, Length, Task, Theme};
use tokio::io;
fn main() -> iced::Result {
    iced::application(Editor::default, Editor::update, Editor::view)
        .title(Editor::title)
        .font(include_bytes!("../fonts/icons.ttf").as_slice())
        .theme(Editor::theme)
        .default_font(Font::MONOSPACE)
        .run()
}
#[derive(Debug, Clone)]
pub enum Error {
    DialogClosed,
    IoError(io::ErrorKind),
}
struct Editor {
    file: Option<PathBuf>,
    content: text_editor::Content,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    FileOpened(Result<(PathBuf, Arc<String>), Error>),
    OpenFile,
    New,
    Save,
    FileSaved(Result<PathBuf, Error>),
}
impl Editor {
    fn default() -> (Self, Task<Message>) {
        (
            Editor {
                file: None,
                content: text_editor::Content::new(),
            },
            Task::perform(
                load_file(concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs",)),
                Message::FileOpened,
            ),
        )
    }
    fn title(&self) -> String {
        String::from("Icy Editor")
    }
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Edit(action) => {
                self.content.perform(action);
                Task::none()
            }
            Message::FileOpened(result) => {
                if let Ok((path, contents)) = result {
                    self.file = Some(path);
                    self.content = text_editor::Content::with_text(&contents);
                }
                Task::none()
            }
            Message::OpenFile => Task::perform(pick_file(), Message::FileOpened),
            Message::New => {
                self.file = None;
                self.content = text_editor::Content::new();
                Task::none()
            }
            Message::Save => {
                let text = self.content.text();
                Task::perform(save_file(self.file.clone(), text), Message::FileSaved)
            }
            Message::FileSaved(result) => {
                if let Ok(path) = result {
                    self.file = Some(path);
                }
                Task::none()
            }
        }
    }
    fn view(&self) -> Element<'_, Message> {
        let controls = row![
            action(new_icon(), "New File", Some(Message::New)),
            Space::new().width(15),
            action(open_icon(), "Open File", Some(Message::OpenFile)),
            Space::new().width(Length::Fill),
            action(save_icon(), "Save File", Some(Message::Save)),
        ];
        let input = text_editor(&self.content).on_action(Message::Edit);
        let ipc = container(input).width(Length::Fill).height(Length::Fill);
        let pos = self.content.cursor().position;
        let line = pos.line;
        let col = pos.column;
        let file_path = text(if let Some(path) = &self.file {
            let path = path.display().to_string();
            if path.len() > 60 {
                format!("...{}", &path[path.len() - 40..])
            } else {
                path
            }
        } else {
            String::from("New File")
        });
        let position = text(format!("{}:{}", line + 1, col + 1));
        let status_bar = row![file_path, horizontal(), position];
        let layout = column![controls, ipc, status_bar]
            .spacing(10)
            .height(Length::Fill);
        container(layout)
            .padding(10)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
    fn theme(&self) -> Theme {
        Theme::SolarizedDark
    }
}

async fn save_file(path: Option<PathBuf>, text: String) -> Result<PathBuf, Error> {
    let path = if let Some(path) = path {
        path
    } else {
        rfd::AsyncFileDialog::new()
            .set_title("Choose a file name...")
            .save_file()
            .await
            .as_ref()
            .map(rfd::FileHandle::path)
            .map(Path::to_owned)
            .ok_or(Error::DialogClosed)?
        // .map(|handle| handle.path().to_owned())?
    };
    tokio::fs::write(&path, &text)
        .await
        .map_err(|error| Error::IoError(error.kind()))?;
    Ok(path)
}

async fn pick_file() -> Result<(PathBuf, Arc<String>), Error> {
    let handle = rfd::AsyncFileDialog::new()
        .set_title("Choose a text file...")
        .pick_file()
        .await
        .ok_or(Error::DialogClosed)?;
    load_file(handle.path()).await
}

async fn load_file(path: impl Into<PathBuf>) -> Result<(PathBuf, Arc<String>), Error> {
    let path = path.into();
    let contents = tokio::fs::read_to_string(&path)
        .await
        .map(Arc::new)
        .map_err(|error| Error::IoError(error.kind()))?;

    Ok((path, contents))
}

fn action<'a, Message: Clone + 'a>(
    _: impl Into<Element<'a, Message>>,
    label: &'a str,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let action = button(text(label));

    if let Some(on_press) = on_press {
        tooltip(
            action.on_press(on_press),
            label,
            tooltip::Position::FollowCursor,
        )
        .style(container::rounded_box)
        .into()
    } else {
        action.style(button::secondary).into()
    }
}

fn new_icon<'a, Message>() -> Element<'a, Message> {
    icon('\u{0e800}')
}

fn save_icon<'a, Message>() -> Element<'a, Message> {
    icon('\u{0e801}')
}

fn open_icon<'a, Message>() -> Element<'a, Message> {
    icon('\u{0f115}')
}

fn icon<'a, Message>(codepoint: char) -> Element<'a, Message> {
    const ICON_FONT: Font = Font::with_name("editor-icons");

    text(codepoint)
        .font(ICON_FONT)
        .shaping(text::Shaping::Basic)
        .into()
}
