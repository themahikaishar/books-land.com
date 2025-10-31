import AdminHeader from "@/components/common/Header/AdminHeader";
import React from "react";
import api from "@/services/api";
import { } from "react-icons/bs";
import { AdminOrdersSection } from "@/components/admin/orders";


export default async function AdminOrdersPage() {
  const [orders] = await Promise.all([api.orders.get_orders()]);

  return (
    <div className="flex flex-col gap-8">
      <AdminHeader />

      <section className="mx-auto w-full max-w-3xl">
        <AdminOrdersSection orders={orders} />
      </section>
    </div>
  );
}