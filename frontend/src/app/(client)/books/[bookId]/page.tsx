import { PageParams } from "@/libs/nextjs";
import api from "@/services/api";
import { BookImage, BookText, BookActionPanel, BookAuthor, BookDetails, ReviewSection } from "@/components/books";
import { BookCard } from "@/components/common/Book";

export default async function BookByIdPage(props: PageParams<{ bookId: string }>) {
  const [book, books, reviews] = await Promise.all([
    api.books.get_book(props.params.bookId),
    api.books.get_books(),
    api.reviews.get_reviews(props.params.bookId),
  ]);

  return (
    <main className="px-6 py-6 grid grid-cols-1 md:grid-cols-3 gap-4 md:gap-8">
      <section className="col-span-2">
        {/* Book Section */}
        <div className="flex flex-col gap-4">
          <BookImage {...book} />
          <BookText {...book} />

          <BookActionPanel {...book} />

          {/* BookDataGroup */}
          <div className="grid grid-cols md:grid-cols-2 gap-4">
            <BookAuthor {...book} />
            <BookDetails {...book} />
          </div>
        </div>

        <ReviewSection book={book} reviews={reviews} />
      </section>

      {/* Right */}
      <div className="">
        <div className="flex flex-col gap-4">
          <h4 className="font-semibold text-sm">Suggested Books</h4>
          {books.map((book) => (
            <BookCard {...book} key={book.id} />
          ))}
        </div>
      </div>
    </main>
  );
}
