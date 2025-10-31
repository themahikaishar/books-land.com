import { BookCard } from "@/components/common/Book";
import api from "@/services/api";
import Link from "next/link";

export default async function HomePage() {
  const books = await api.books.get_books();

  return (
    <>
      {/* Hero */}
      <section className="min-h-[50vh] py-4 md:py-8 flex flex-col items-center justify-center gap-4 bg-gradient-to-tr from-purple-950 to-cyan-950">
        <h1 className="font-semibold text-5xl text-center">World's Largets Book Store</h1>
        <p className="max-w-[70ch] text-center text-white/70">Reading is a hobbiy. But makes you more stronger than other.</p>
      </section>

      <main className="">
        {/* Cards */}
        <div className="px-6 py-6 grid grid-cols-1 //sm:grid-cols-2 md:grid-cols-3 lg:grid-col-4 gap-4">
          {books.map((book) => (
            <BookCard {...book} key={book.id} />
          ))}
        </div>
      </main>
    </>
  );
}
