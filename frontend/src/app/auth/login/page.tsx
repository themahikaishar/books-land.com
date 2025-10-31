import { AuthForm } from "@/components/auth";
import { Input } from "@/components/ui";

export default function LoginPage() {
  return (
    <AuthForm
      name="Login"
      des="World's largest book store"
      submit="Login"
      navigation={{
        name: "Sign Up",
        des: "Havn't any account? ",
        link: "/auth/signup",
      }}
    >
      <Input label="Username" id="username" name="username" placeholder="Guest User" required />
      <Input type="password" label="Password" id="password" name="password" placeholder="**** **** ***" required />
    </AuthForm>
  );
}
