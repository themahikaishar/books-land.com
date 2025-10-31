import AdminHeader from "@/components/common/Header/AdminHeader";
import Link from "next/link";
import React from "react";
import { BiSearch } from "react-icons/bi";
import api from "@/services/api";
import { BsBookshelf } from "react-icons/bs";
import { Button, Table } from "@/components/ui";
import { SearchBar } from "@/components/admin";

export default async function AdminHome() {
  const [books] = await Promise.all([api.books.get_books()]);
  return (
    <div className="flex flex-col gap-8">
      <AdminHeader />

      <section className="mx-auto w-full max-w-3xl">
        <div className="flex items-center gap-4">
          <SearchBar />

          <div className="flex-none flex items-center gap-4">
            <Button text="Add Book" />
          </div>
        </div>

        <div className="my-8"></div>

        <Table.Table
          data={books}
          headers={["Id", "Name", "Author", "Avaiable", "Action"]}
          renderItem={(item) => (
            <Table.Row key={item.id}>
              <Table.Col>{item.id}</Table.Col>
              <Table.Col>{item.name}</Table.Col>
              <Table.Col>{item.des}</Table.Col>
              <Table.Col>true</Table.Col>
              <Table.Col>
                <div className="">
                  <button className="">Delete</button>
                </div>
              </Table.Col>
            </Table.Row>
          )}
        />
      </section>
    </div>
  );
}