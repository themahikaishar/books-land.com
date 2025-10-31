import { User, get_user } from "../users"

export type AuthReply = {
  token: String,
}

export async function signup(name: string, email: string, password: string): Promise<AuthReply> {
  return { token: "token " } 
}
export async function login(username: string, password: string): Promise<AuthReply> {
  return { token: "token " } 
}
export async function logout(token: string): Promise<null> {
  return null
}

export async function auth_user(token: string): Promise<User> {
  return await get_user("1");
}
