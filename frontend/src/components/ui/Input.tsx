import React from "react";

interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {
  label: string;
}

export function Input({ label, ...props }: InputProps) {
  return (
    <div className="">
      <label className="text-sm font-semibold text-white/80" htmlFor={props?.id}>
        {label}
      </label>

      <div className="mt-2 px-4 py-2 border-2 border-purple-900 rounded-md">
        <input className="w-full bg-transparent outline-none" {...props} />
      </div>
    </div>
  );
}