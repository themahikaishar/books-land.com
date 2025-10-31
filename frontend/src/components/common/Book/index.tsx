import Link from "next/link";
import { Book } from "@/services/api/books";

export function BookCard(props: Book) {
  return (
    <Link href={`/books/${props.id}`}>
      <article className="bg-white/10 rounded-md cursor-pointer shadow-md hover:bg-white/20">
        {/* Image */}
        <div className="aspect-video rounded-tl-md rounded-tr-md overflow-hidden select-none">
          <img className="w-full h-full contain transition-all hover:scale-110" src={props.img} alt={props.name} />
        </div>

        {/* TextSection */}
        <div className="px-6 py-4 flex justify-between">
          {/* LeftText */}
          <div className="w-full ">
            {/* Info */}
            <h3 className="text-lg font-semibold line-clamp-1">{props.name}</h3>
            <p className="text-white/70 line-clamp-1">{props.des}</p>

            {/* Price */}
            <div className="flex flex-wrap gap-4">
              <div className="mt-2 text-sm">
                <strong className="font-semibold">Price: </strong>
                <span className="">{"10"} USDT</span>
              </div>
              {/* <div className="mt-2 text-sm">
              <strong className="font-semibold">Author: </strong>
              <span className="">mdmahikaishar</span>
            </div> */}
            </div>
          </div>

          {/* RightText */}
          <div className="flex-none">
            <button className="px-4 py-2 font-semibold text-sm bg-purple-800 rounded-md hover:bg-purple-600">Order Now</button>
          </div>
        </div>
      </article>
    </Link>
  );
}
