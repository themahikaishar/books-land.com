"use client";
import React, { useEffect, useRef, useState } from "react";
import { Order } from "@/services/api/orders";
import { Button, Table, Tabs } from "../ui";
import api from "@/services/api";
import { Loading } from "../common";

export function AdminOrdersSection(props: { orders: Order[] }) {
  const [loading, setLoading] = useState(false);
  const [orders, setOrders] = useState(props.orders);
  const [activeTab, setActiveTab] = useState("All");
  const previousState = useRef({ activeTab: "All" });

  const handleOnTabChange = (tab: string) => {
    setActiveTab(tab);
  };

  useEffect(() => {
    if (loading || previousState.current.activeTab == activeTab) return;

    setLoading(true);

    api.orders
      .get_orders({
        last: orders[orders.length - 1].id,
        ...(activeTab == "All" ? {} : { state: activeTab }),
      })
      .then((data) => {
        setOrders(orders);
        setLoading(false);
        previousState.current.activeTab = activeTab;
      });
  }, [activeTab]);

  return (
    <>
      <Tabs className="mx-auto w-full max-w-3xl" tabs={ADMIN_ORDER_TABS} active={activeTab} onTabChange={handleOnTabChange}>
        {loading ? (
          <div className="">
            <Loading />
          </div>
        ) : (
          <div className="">
            <Table.Table data={orders} headers={["Id", "Name", "Location", "State", "Action"]} renderItem={OrderItem} />
          </div>
        )}
      </Tabs>
    </>
  );
}

export function OrderItem(item: Order) {
  const [orderState, setOrderState] = useState("pending");

  const handleChangeOrderState = async () => {
    // api.orders.change_order_state(item.id)
    //   .then(data => orderState(data));
  };

  return (
    <Table.Row key={item.id}>
      <Table.Col>{item.id}</Table.Col>
      <Table.Col>{item.book_name}</Table.Col>
      <Table.Col>{item.address}</Table.Col>
      <Table.Col>{item.state}</Table.Col>
      <Table.Col>{orderState == "done" ? <Button text="Done" disabled /> : <Button text="Next Step" onClick={handleChangeOrderState} />}</Table.Col>
    </Table.Row>
  );
}
