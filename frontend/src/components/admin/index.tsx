
import { BiSearch } from "react-icons/bi";

export function SearchBar() {
  return (
    <form className="w-full h-10 px-4 flex items-center gap-4 bg-purple-800 rounded-md">
      <BiSearch className="flex-none" />
      <input className="w-full bg-transparent outline-none" type="text" placeholder="Type Here To Search..." />
      <button type="submit" hidden></button>
    </form>
  );
}

