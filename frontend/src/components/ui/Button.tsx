import { IconType } from "react-icons";

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  text?: string;
  icon?: IconType;
  variant?: "square" | "video";
}

export function Button({text, icon, variant, ...props}: ButtonProps) {
  return (
    <button className="px-5 h-10 text-sm font-semibold bg-purple-800 rounded-md hover:bg-purple-600" {...props}>
      <span className="">{text}</span>
    </button>
  );
}
