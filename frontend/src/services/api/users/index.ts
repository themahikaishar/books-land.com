import { Id } from "../database";

export interface User {
  id: Id;
  name: string;
  img: string;
}

export async function get_user(user_id: Id): Promise<User> {
  return { id: "01", name: "Guest User", img: "Guest Image" };
}
