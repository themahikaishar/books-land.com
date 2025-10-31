import Link from "next/link";
import { IconType } from "react-icons";
import { BiUserCircle, BiNotification, BiPackage } from "react-icons/bi";

export default function AdminHeader() {
  return (
    <>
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
      
      <div className="my-8"></div>

      <AdminTabs />
    </>
  );
}

export function HeaderButton(props: { icon: IconType }) {
  return (
    <button className="h-10 aspect-square grid place-items-center bg-white/10 rounded-full hover:bg-white/20">
      <props.icon className="text-xl" />
    </button>
  );
}

export function AdminTabs() {
  return (
    <div className="mx-auto w-fit px-6 py-4 flex items-center justify-center gap-4 rounded-md bg-purple-900">
      <TabItem name="Dashboard" href="/admin" />
      <TabItem name="Books" href="/admin/books" />
      <TabItem name="Categories" href="/admin/categories" />
      <TabItem name="Users" href="/admin/users" />
      <TabItem name="Orders" href="/admin/orders" />
      <TabItem name="Setting" href="/admin/setting" />
    </div>
  );
}

export function TabItem(props: { name: string; href: string }) {
  return (
    <Link className="px-4 py-2 text-sm font-semibold bg-white/10 rounded-md hover:bg-white/20" href={props.href}>
      {props.name}
    </Link>
  );
}
