import { Id, Date as DateTime } from "../database";


export enum OrderState {
  Pending,
  Delivering,
  Received,
}

export interface Order {
  id: Id;
  state: OrderState,
  address: string,
  book_name: string,
  book_id: Id,
  user_id: Id,
  created_at: DateTime,
  updated_at: DateTime,
}


export async function create_order(address: string, book_id: string, token: string): Promise<null> {
  return null
}

export async function get_order(order_id: Id): Promise<Order> {
  return {} as any;
}

export async function get_orders(query?: { last?: string, state?: string }): Promise<Order[]> {
  return [];
}

export async function change_order_state(order_id: Id): Promise<string> {
  return "done";
}