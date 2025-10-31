import { Id, Date as DateTime } from "../database";

export interface Book {
  id: Id;
  name: string;
  des: string;
  img: string;
  is_available: boolean;
  created_at: DateTime;
}

export async function create_book(name: string, des: string, img: string, token: string): Promise<null> {
  return null;
}

export async function get_book(book_id: Id): Promise<Book> {
  return {
    id: "01",
    name: "one",
    des: "ond des",
    img: "/imgs/zero.jpg",
    is_available: true,
    created_at: new Date().toISOString(),
  };
}

export async function get_books(): Promise<Book[]> {
  return [
    {
      id: "01",
      name: "one",
      des: "ond des",
      img: "/imgs/zero.jpg",
      is_available: true,
      created_at: new Date().toISOString(),
    },
    {
      id: "02",
      name: "two",
      des: "two des",
      img: "/imgs/zero.jpg",
      is_available: true,
      created_at: new Date().toISOString(),
    },
    {
      id: "02",
      name: "three",
      des: "three des",
      img: "/imgs/zero.jpg",
      is_available: true,
      created_at: new Date().toISOString(),
    },
  ];
}
