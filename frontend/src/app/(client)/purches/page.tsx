import { PageParams } from "@/libs/nextjs";
import api from "@/services/api";
import { BookImage, BookText, BookActionPanel,} from "@/components/books";
import { BookCard } from "@/components/common/Book";
import { Button, Input } from "@/components/ui";

export default async function PurchesPage(props: PageParams<{}, { bookId: string }>) {
  const [book, books] = await Promise.all([
    api.books.get_book(props.searchParams.bookId),
    api.books.get_books(),
  ]);

  return (
    <main className="px-6 py-6 grid grid-cols-1 md:grid-cols-3 gap-4 md:gap-8">
      <section className="col-span-2">
        {/* Book Section */}
        <div className="flex flex-col gap-4">
          <BookImage {...book} />
          <BookText {...book} />
          <BookActionPanel {...book} />
        </div>

        <PurchesForm />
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

export function PurchesForm() {
  return (
    <form className="flex flex-col gap-4">
      <Input label="Address" id="address" name="address" placeholder="Mirpur 10, Dhaka" required />
      <Input label="Number" id="number" name="number" placeholder="+880 1400 314120" required />
      <Button type="submit" text="Purche Now" />
    </form>
  );
}
