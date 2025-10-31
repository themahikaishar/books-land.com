import { Header } from "@/components/common";

export default async function ClientLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <>
      <Header />

      {children}
    </>
  );
}
