import { Id, Date as DateTime } from "../database";

export interface Category {
  id: Id;
  name: string,
  created_at: DateTime,
}

export async function create_category(name: string): Promise<null> {
  return null;
}

export async function get_categories(): Promise<Category[]> {
  return [];
}