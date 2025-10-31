import { Id, Date as DateTime } from "../database";

export interface Review {
  id: Id;
  user_id: Id;
  user_name: string;
  user_img: string;
  review: string;
  created_at: DateTime;
}

export async function create_review(comment: string, book_id: string, token: string): Promise<null> {
  return null;
}

export async function get_review(review_id: Id): Promise<Review> {
  return {} as any;
}

export async function get_reviews(book_id: Id): Promise<Review[]> {
  return [
    {
      id: "001",
      user_id: "002",
      user_img: "/imgs/one.jpg",
      user_name: "Mdmahikaishar",
      review: "greate book",
      created_at: new Date().toISOString(),
    },
  ];
}
