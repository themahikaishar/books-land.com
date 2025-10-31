"use client";
import React from "react";

interface TabsProps extends React.HTMLAttributes<HTMLDivElement> {
  tabs: { name: string }[];
  active: string;
  onTabChange: (tab: string) => void;
  children: React.ReactNode;
}

export function Tabs({ tabs, active, onTabChange, children, ...props }: TabsProps) {
  return (
    <div className="">
      {/* TabHead */}
      <div className="mx-auto w-fit px-6 py-4 flex items-center justify-center gap-4 rounded-md bg-purple-900">
        {tabs.map((item) => (
          <button
            className={`px-4 py-2 text-sm font-semibold rounded-md hover:bg-white/20 ${item.name == active ? "bg-white/20" : "bg-white/10"} `}
            onClick={() => onTabChange(item.name)}
          >
            {item.name}
          </button>
        ))}
      </div>

      {/* TabContent */}
      <div className="" {...props}>
        {children}
      </div>
    </div>
  );
}
