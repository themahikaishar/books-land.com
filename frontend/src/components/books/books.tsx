import { Book } from "@/services/api/books";

export function BookImage(props: Book) {
  return (
    <div className="w-full aspect-video rounded-md overflow-hidden select-none">
      <img className="w-full h-full contain transition-all hover:scale-110" src={props.img} alt={props.name} />
    </div>
  );
}

export function BookText(props: Book) {
  return (
    <div className="px-6 py-4 bg-white/10 rounded-md shadow-md">
      <h3 className="text-lg font-semibold line-clamp-1">{props.name}</h3>
      <p className="text-white/70 line-clamp-1">{props.des}</p>
    </div>
  );
}

export function BookActionPanel(_props: Book) {
  return (
    <div className="px-6 py-4 grid grid-cols-3 gap-4 bg-white/10 rounded-md shadow-md">
      <button className="px-4 py-2 font-semibold text-sm bg-purple-800 rounded-md hover:bg-purple-600">Order Now</button>
      <button className="px-4 py-2 font-semibold text-sm bg-purple-800 rounded-md hover:bg-purple-600">Review</button>
      <button className="px-4 py-2 font-semibold text-sm bg-purple-800 rounded-md hover:bg-purple-600">Share</button>
    </div>
  );
}

export function BookAuthor(props: Book) {
  return (
    <div className="px-6 py-4 bg-white/10 rounded-md shadow-md">
      <div className="mx-auto h-24 aspect-square bg-white/10 border-2 border-white/20 rounded-full"></div>
      <div className="mt-4"></div>

      <h3 className="text-lg font-semibold line-clamp-1">{props.name}</h3>
      <p className="text-white/70 line-clamp-1">{props.des}</p>
    </div>
  );
}

export function BookDetails(_props: Book) {
  return (
    <div className="px-6 py-4 flex flex-col gap-2 bg-white/10 rounded-md shadow-md">
      <FixedNameValueField name="Price" value="39 USDT" />
      <FixedNameValueField name="Order" value="0.5K" />
      <FixedNameValueField name="Sold" value="125K" />
      <FixedNameValueField name="Rating" value="5 Start" />
      <FixedNameValueField name="Review" value="5K" />
    </div>
  );
}

export function FixedNameValueField(props: { name: string; value: string }) {
  return (
    <div className="flex items-center cursor-pointer">
      <strong className="w-full text-left font-semibold text-white/80">{props.name}</strong>
      <span className="flex-none text-right">{props.value}</span>
    </div>
  );
}
