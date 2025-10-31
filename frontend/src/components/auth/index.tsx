import Link from "next/link";
import React from "react";
import { Button } from "../ui";

interface AuthFormProps {
  children: React.ReactNode,
  name: string,
  des: string,
  submit: string,
  navigation: {
    name: string,
    des: string,
    link: string,
  }
}

export function AuthForm(props: AuthFormProps) {
  return (
    <div className="">
      <form className="" action="">
        <h1 className="text-2xl font-semibold text-center">{props.name}</h1>
        <p className="text-sm text-center">{props.des}</p>

        {props.children}

        <Button type="submit" text={props.submit} />

        <div className="">
          <p className="text-center">{props.navigation.des} <Link href={props.navigation.link}>{props.navigation.name}</Link></p>
        </div>
      </form>
    </div>
  );
}
