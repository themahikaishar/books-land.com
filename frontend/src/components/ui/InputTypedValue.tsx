"use client";
import React from "react";
import { BiPlus, BiMinus } from "react-icons/bi";

interface InputTypedValuesProps extends React.InputHTMLAttributes<HTMLInputElement> {
  label: string;
}

export function InputTypedValues({ label, ...props }: InputTypedValuesProps) {
  const [values, setValues] = React.useState<string[]>([]);
  const refInput = React.useRef({} as HTMLInputElement);

  const handleAddValue = () => {
    let value = refInput.current.value;

    if (!value) return;

    setValues((pre) => [...pre, value]);

    refInput.current.value = "";
  };

  const handleRemoveValue = (id: string) => {
    return () => {
      setValues((pre) => pre.filter((item) => item != id));
    };
  };

  return (
    <div className="">
      <label className="text-sm font-semibold text-white/80" htmlFor={props?.id}>
        {label}
      </label>

      <div className="mt-2 px-4 py-2 flex flex-wrap gap-2 border-2 border-purple-900 rounded-md">
        {values.map((item) => (
          <AddedItem name={item} onClick={handleRemoveValue(item)} key={item} />
        ))}

        <div className="px-2 py-1 flex items-center gap-2 border-2 border-purple-800 rounded-md">
          <input className="w-full text-sm bg-transparent outline-none" {...props} ref={refInput} />
          <button className="aspect-square grid place-items-center border-2 border-purple-800 rounded-sm" type="button" onClick={handleAddValue}>
            <BiPlus />
          </button>
        </div>
      </div>
    </div>
  );
}

function AddedItem(props: { name: string; onClick: () => void }) {
  return (
    <div className="px-2 py-1 flex items-center gap-2 border-2 border-purple-800 rounded-md">
      <p className="text-sm">{props.name}</p>

      <button className="aspect-square grid place-items-center border-2 border-purple-800 rounded-sm" type="button" onClick={props.onClick}>
        <BiMinus />
      </button>
    </div>
  );
}
