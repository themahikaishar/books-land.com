import { Book } from "../books";
import { Id, Date as DateTime } from "../database";

export interface BookCategory {
  book_id: Id,
  category_id: Id
}



export async function get_categorized_books(category_id: Id): Promise<Book[]> {
  return [];
}