import { IconType } from "react-icons";
import { BiUserCircle, BiNotification, BiPackage } from "react-icons/bi";

export default function Header() {
  return (
    <header className="h-16 px-4 md:px-8 grid grid-cols-4 bg-purple-900">
      <div className="flex items-center gap-4">
        <a className="font-semibold text-xl" href="">
          BooksLand
        </a>
      </div>

      <div className="col-span-2 flex items-center gap-4">{/* Searchbar */}</div>

      <div className="flex items-center justify-end gap-4">
        <HeaderButton icon={BiPackage} />
        <HeaderButton icon={BiNotification} />
        <HeaderButton icon={BiUserCircle} />
      </div>
    </header>
  );
}

export function HeaderButton(props: { icon: IconType }) {
  return (
    <button className="h-10 aspect-square grid place-items-center bg-white/10 rounded-full hover:bg-white/20">
      <props.icon className="text-xl" />
    </button>
  );
}
