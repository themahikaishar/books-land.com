import React from "react";
import api from "@/services/api";
import { } from "react-icons/bs";
import { ClientOrdersSection } from "@/components/orders";


export default async function OrdersPage() {
  const [orders] = await Promise.all([api.orders.get_orders()]);

  return (
    <div className="flex flex-col gap-8">
      <section className="mx-auto w-full max-w-3xl">
        <ClientOrdersSection orders={orders} />
      </section>
    </div>
  );
}