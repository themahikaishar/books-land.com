import { AuthForm } from "@/components/auth";
import { Input } from "@/components/ui";

export default function SignupPage() {
  return (
    <AuthForm
      name="Sign Up"
      des="World's largest book store"
      submit="Signup"
      navigation={{
        name: "Login",
        des: "Have an account? ",
        link: "/auth/login",
      }}
    >
      <Input label="User Name" id="name" name="name" placeholder="Guest User" required />
      <Input type="email" label="Email" id="email" name="email" placeholder="guest.user@email.com" required />
      <Input type="password" label="Password" id="password" name="password" placeholder="**** **** ***" required />
    </AuthForm>
  );
}
