import AdminHeader from "@/components/common/Header/AdminHeader";
import Link from "next/link";
import React from "react";
import { Button, Input, InputTypedValues } from "@/components/ui";
import { PageParams } from "@/libs/nextjs";
import api from "@/services/api";

export default async function AdminEditBookPage(props: PageParams<{bookId: string}>) {
  const [book] = await Promise.all([
    api.books.get_book(props.params.bookId)
  ]);

  return (
    <div className="flex flex-col gap-8">
      <AdminHeader />

      {/* AddBookForm */}
      <form className="mx-auto max-w-md w-full flex flex-col gap-4" action="">
        <Input label="Name" id="book_name" name="book_name" placeholder="Never Finished" defaultValue={book.name} required />
        <Input label="Describtion" id="book_des" name="book_des" placeholder="A motivation based book." defaultValue={book.des} required />
        <Input label="Price" type="number" id="book_price" name="book_price" placeholder="100" defaultValue={"book.price"} required />
        <Input label="Image" type="file" id="book_img" name="book_img" required />

        <InputTypedValues label="Categories" id="book_categories" name="book_categories" placeholder="Self Improvement" />

        <Button text="Add Book" />
      </form>
    </div>
  );
}
