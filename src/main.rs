use iced::Element;
use iced::widget::{Button, button, column, row, scrollable, text, text_input};
use rand::Rng;
use std::fs::{self, File, read_dir};
use std::io::Write;
use std::path::Path;

fn main() -> iced::Result {
    iced::run(
        "Password Manager",
        PasswordManager::update,
        PasswordManager::view,
    )
}

enum Page {
    CreatePassword,
    Login,
    Main,
    PasswordCreation,
}

impl Default for Page {
    fn default() -> Self {
        if Path::new("pswrd.txt").exists() {
            Page::Login
        } else {
            Page::CreatePassword
        }
    }
}

struct Container {
    website: String,
    username: String,
    password: String,
}

#[derive(Debug, Clone)]
enum Message {
    LoginInput(String),
    CreateNewPswrd(String),
    CreateNew,
    BackToMain,
    WebsiteInput(String),
    UsernameInput(String),
    PasswordInput(String),
    Add,
    AddPswrd,
    Generate,
}

struct PasswordManager {
    content: String,
    page: Page,
    saves: Vec<Container>,
    website: String,
    username: String,
    password: String,
}
impl Default for PasswordManager {
    fn default() -> Self {
        let mut saves = Vec::new();
        if Path::new("saves.txt").exists() {
            let file = fs::read_to_string("saves.txt").unwrap();
            let mut user = "";
            let mut web = "";
            let mut pas = "";
            let mut i = 0;
            for key in file.split_ascii_whitespace() {
                println!("{} {}", i, key);
                if i == 0 {
                    user = key;
                }
                if i == 1 {
                    web = key;
                }
                if i == 2 {
                    pas = key;
                }
                if pas != "" {
                    saves.push(Container {
                        website: user.to_string(),
                        username: web.to_string(),
                        password: pas.to_string(),
                    });
                    user = "";
                    web = "";
                    pas = "";
                    i = -1;
                }
                i += 1;
            }
        }

        PasswordManager {
            content: "".to_string(),
            page: Page::default(),
            saves,
            website: "".to_string(),
            username: "".to_string(),
            password: "".to_string(),
        }
    }
}
impl PasswordManager {
    fn view(&self) -> Element<'_, Message> {
        match self.page {
            Page::CreatePassword => {
                return column![
                    text_input("Create Password", &self.content).on_input(Message::CreateNewPswrd),
                    button("Add New Password").on_press(Message::AddPswrd)
                ]
                .into();
            }
            Page::Login => {
                return text_input("Master Password", &self.content)
                    .on_input(Message::LoginInput)
                    .into();
            }
            Page::Main => {
                let mut column = column![button("Create New").on_press(Message::CreateNew)];
                for element in &self.saves {
                    column = column.push(row![
                        text!("{}", element.website),
                        text!(" | "),
                        text!("{}", element.username),
                        text!(" | "),
                        text!("{}", element.password),
                    ]);
                }
                return scrollable(column).into();
            }
            Page::PasswordCreation => {
                return column![
                    row![
                        button("Back to Main").on_press(Message::BackToMain),
                        button("Generate").on_press(Message::Generate)
                    ],
                    row![
                        text_input("Website", &self.website).on_input(Message::WebsiteInput),
                        text_input("Username", &self.username).on_input(Message::UsernameInput),
                        text_input("Password", &self.password).on_input(Message::PasswordInput)
                    ],
                    button("Add").on_press(Message::Add)
                ]
                .into();
            }
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::LoginInput(content) => {
                self.content = content;
                if self.content == fs::read_to_string("pswrd.txt").unwrap() {
                    self.page = Page::Main;
                }
            }
            Message::CreateNewPswrd(content) => {
                self.content = content;
            }
            Message::AddPswrd => {
                match file_create(self.content.clone(), "pswrd.txt".to_string()) {
                    Ok(_) => {}
                    Err(err) => println!("{}", err),
                }
                self.page = Page::Main;
            }
            Message::CreateNew => self.page = Page::PasswordCreation,
            Message::BackToMain => {
                self.page = Page::Main;
                self.website.clear();
                self.username.clear();
                self.password.clear();
            }
            Message::Generate => {
                self.password = generate_pswrd();
            }
            Message::Add => {
                if !self.website.is_empty()
                    && !self.username.is_empty()
                    && !self.password.is_empty()
                {
                    self.saves.push(Container {
                        website: self.website.clone(),
                        username: self.username.clone(),
                        password: self.password.clone(),
                    });
                    match saves_file_create(
                        self.website.clone(),
                        self.username.clone(),
                        self.password.clone(),
                    ) {
                        Ok(_) => {}
                        Err(err) => println!("{}", err),
                    }
                    self.website.clear();
                    self.username.clear();
                    self.password.clear();
                }
            }
            Message::WebsiteInput(content) => self.website = content,
            Message::UsernameInput(content) => self.username = content,
            Message::PasswordInput(content) => self.password = content,
        }
    }
}

fn file_create(s: String, path: String) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(s.as_bytes())?;
    Ok(())
}
fn saves_file_create(web: String, user: String, pswrd: String) -> std::io::Result<()> {
    let text = format!("{} {} {} ", web, user, pswrd);
    if Path::new("saves.txt").exists() {
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("saves.txt")?;
        file.write_all((fs::read_to_string("saves.txt").unwrap() + &text).as_bytes())?;
        Ok(())
    } else {
        file_create(text, "saves.txt".to_string())?;
        Ok(())
    }
}
fn generate_pswrd() -> String {
    let mut rng = rand::rng();
    let password: String = (0..10)
        .map(|_| rng.sample(rand::distr::Alphanumeric) as char)
        .collect();
    password
}
