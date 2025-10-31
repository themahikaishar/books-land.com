use crate::{
    database::Id,
    modules::{
        app::{CreateReply, Reply},
        auth::schemas::SignupPayload,
        books::schemas::{BookCreatePayload, BookReply},
    },
};

#[tokio::test]
async fn quick_dev() -> anyhow::Result<()> {
    auth_tests::test_auth().await?;

    let users = auth_tests::dummy_users();
    let books = dummy_books();

    // login
    println!("login...");
    let token = auth_tests::get_login_token(&users[0]).await?;

    // create book
    println!("create-book...");
    let book_one = test_create_book(&token, &books[0]).await?;
    test_create_book(&token, &books[1]).await?;
    test_create_book(&token, &books[2]).await?;

    // get book
    println!("get-books...");
    test_get_book(book_one, &books[0], &users[0]).await?;

    // get books
    println!("get-books...");
    test_get_books(books.len()).await?;

    Ok(())
}

pub async fn test_get_books(book_len: usize) -> anyhow::Result<()> {
    let response = reqwest::Client::new()
        .get("http://127.0.0.1:8080/api/books")
        .send()
        .await?;

    let body = response.json::<Reply<Vec<BookReply>>>().await?;

    assert_eq!(body.data.len(), book_len, "Books data len");

    Ok(())
}

pub async fn test_get_book(
    book_id: Id,
    book: &BookCreatePayload,
    user: &SignupPayload,
) -> anyhow::Result<()> {
    let response = reqwest::Client::new()
        .get(&format!("http://127.0.0.1:8080/api/books/{book_id}"))
        .send()
        .await?;

    let body = response.json::<Reply<BookReply>>().await?;

    assert_eq!(body.data.id, book_id, "Book id");

    assert_eq!(body.data.name, book.name, "Book name");
    assert_eq!(body.data.des, book.des, "Book des");
    assert_eq!(body.data.img, book.img, "Book img");

    assert_eq!(body.data.user_name, user.name, "Book user name");
    // assert!(body.data.user_img, "Book user img");

    Ok(())
}

pub async fn test_create_book(token: &str, book: &BookCreatePayload) -> anyhow::Result<Id> {
    let response = reqwest::Client::new()
        .post("http://127.0.0.1:8080/api/books")
        .header("authorization", token)
        .json(&book)
        .send()
        .await?;

    println!("--- {response:?}");

    let body = response.json::<Reply<CreateReply>>().await?;

    // assert!(body.data.id, "Book id");

    Ok(body.data.id)
}

pub fn dummy_books() -> Vec<BookCreatePayload> {
    vec![
        BookCreatePayload {
            name: "Book One".to_string(),
            des: "Book des one".to_string(),
            img: "/imgs/01.jpg".to_string(),
        },
        BookCreatePayload {
            name: "Book Two".to_string(),
            des: "Book des Two".to_string(),
            img: "/imgs/02.jpg".to_string(),
        },
        BookCreatePayload {
            name: "Book Three".to_string(),
            des: "Book des three".to_string(),
            img: "/imgs/03.jpg".to_string(),
        },
    ]
}

pub mod auth_tests {
    use crate::{
        constances::AUTH_TOKEN,
        modules::{
            app::Reply,
            auth::schemas::{AuthReply, SignupPayload},
        },
    };

    pub async fn test_auth() -> anyhow::Result<()> {
        let users = dummy_users();

        println!("singup...");
        test_singup(&users[0]).await?;
        println!("signup-agian...");
        test_singup_again(&users[0]).await?;

        println!("login...");
        test_login(&users[0]).await?;

        Ok(())
    }

    pub async fn test_login(user: &SignupPayload) -> anyhow::Result<()> {
        let response = reqwest::Client::new()
            .post("http://127.0.0.1:8080/api/auth/login")
            .json(user)
            .send()
            .await?;

        let cookie = get_cookie(&response, AUTH_TOKEN);

        let body = response.json::<Reply<AuthReply>>().await?;

        assert!(cookie.is_some(), "Cookie not found.");

        assert!(!body.data.token.is_empty(), "Token not found.");

        Ok(())
    }

    pub async fn test_singup(user: &SignupPayload) -> anyhow::Result<()> {
        let response = reqwest::Client::new()
            .post("http://127.0.0.1:8080/api/auth/signup")
            .json(user)
            .send()
            .await?;

        let cookie = get_cookie(&response, AUTH_TOKEN);

        let body = response.json::<Reply<AuthReply>>().await?;

        assert!(cookie.is_some(), "Cookie not found.");
        assert!(body.data.token.len() > 5, "Token not found.");

        Ok(())
    }

    pub async fn test_singup_again(user: &SignupPayload) -> anyhow::Result<()> {
        let response = reqwest::Client::new()
            .post("http://127.0.0.1:8080/api/auth/signup")
            .json(user)
            .send()
            .await?;

        let cookie = get_cookie(&response, AUTH_TOKEN);

        let body = response.json::<Reply<AuthReply>>().await;

        assert_eq!(cookie, None, "Cookie is found.");
        assert!(body.is_err(), "Body is found.");

        Ok(())
    }

    pub async fn get_login_token(user: &SignupPayload) -> anyhow::Result<String> {
        let response = reqwest::Client::new()
            .post("http://127.0.0.1:8080/api/auth/login")
            .json(user)
            .send()
            .await?;

        let body = response.json::<Reply<AuthReply>>().await?;

        Ok(body.data.token)
    }

    pub fn get_cookie(response: &reqwest::Response, name: &str) -> Option<String> {
        response
            .cookies()
            .find(|cookie| cookie.name() == name)
            .map(|cookie| cookie.value().to_string())
    }

    pub fn dummy_users() -> Vec<SignupPayload> {
        vec![
            SignupPayload {
                name: "Test User One".to_string(),
                email: "test-user-one@email.com".to_string(),
                pass: "test-user-one".to_string(),
            },
            SignupPayload {
                name: "Test User Two".to_string(),
                email: "test-user-two@email.com".to_string(),
                pass: "test-user-two".to_string(),
            },
        ]
    }
}
