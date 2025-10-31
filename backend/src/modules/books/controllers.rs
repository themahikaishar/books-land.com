use super::schemas::{BookCreatePayload, BookReply, GetBookByIdParams};
use crate::{
    database,
    errors::Result,
    middlewares::AuthContext,
    modules::app::{CreateReply, Reply},
};
use axum::{extract::Path, Json};

pub async fn create_book_handler(
    auth_context: AuthContext,
    Json(payload): Json<BookCreatePayload>,
) -> Result<Json<Reply<CreateReply>>> {
    let connection = database::connection().await?;

    let book_id =
        super::services::create_book(&connection, payload, auth_context.user_id()).await?;

    // let body = json!({
    //     "success": true,
    //     "id": book_id
    // });

    let body = Reply {
        success: true,
        data: CreateReply { id: book_id },
    };

    Ok(Json(body))
}

pub async fn get_book_handler(
    Path(book_params): Path<GetBookByIdParams>,
) -> Result<Json<Reply<BookReply>>> {
    let connection = database::connection().await?;

    let book = super::services::get_book(&connection, book_params.book_id).await?;

    // let body = json!({
    //     "success": true,
    //     "book": book
    // });

    let body = Reply {
        success: true,
        data: book,
    };

    Ok(Json(body))
}

pub async fn get_books_handler() -> Result<Json<Reply<Vec<BookReply>>>> {
    let connection = database::connection().await?;

    let books = super::services::get_books(&connection).await?;

    // let body = json!({
    //     "success": true,
    //     "books": books
    // });

    let body = Reply {
        success: true,
        data: books,
    };

    Ok(Json(body))
}
