interface TableProps<T> extends React.HTMLAttributes<HTMLTableElement> {
  data: T[];
  headers: string[];
  renderItem: (item: T) => React.ReactNode;
}
interface TableRow extends React.HTMLAttributes<HTMLTableRowElement> {
  children: React.ReactNode;
}
interface TableCol extends React.HTMLAttributes<HTMLTableColElement> {
  children: React.ReactNode;
}
interface TableHeadCol extends React.HTMLAttributes<HTMLTableHeaderCellElement> {
  children: React.ReactNode;
}

export class Table {
  public static Table<T>(props: TableProps<T>) {
    return (
      <div className="border-2 rounded-md shadow-md overflow-hidden">
        <table className="w-full">
          <thead className="border-b-2">
            {props.headers.map((item) => (
              <Table.HeadCol key={item}>{item}</Table.HeadCol>
            ))}
          </thead>

          <tbody className="">{props.data.map((item) => props.renderItem(item))}</tbody>
        </table>
      </div>
    );
  }

  public static Row(props: TableRow) {
    return <tr className="border-b-2 last:border-b-0 bg-white/10 hover:bg-white/20 cursor-pointer">{props.children}</tr>;
  }

  public static Col(props: TableCol) {
    return <td className="px-2 py-2 border-r-2 last:border-r-0">{props.children}</td>;
  }

  private static HeadCol(props: TableHeadCol) {
    return (
      <th className="px-2 py-2 border-r-2 last:border-r-0 text-center bg-purple-900 select-none">
        <td className="text-center">{props.children}</td>
      </th>
    );
  }
}
