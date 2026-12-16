import type { ReactNode } from "react";

export interface NavItem<Id extends string> {
  id: Id;
  label: string;
}

/** Kerangka jendela utama: sidebar navigasi modul + area halaman. */
export function AppShell<Id extends string>({
  nav,
  current,
  onNavigate,
  children,
}: {
  nav: readonly NavItem<Id>[];
  current: Id;
  onNavigate: (id: Id) => void;
  children: ReactNode;
}) {
  return (
    <div className="flex h-screen bg-slate-50 text-slate-900">
      <aside className="flex w-56 shrink-0 flex-col border-r border-slate-200 bg-white">
        <div className="flex h-14 items-center border-b border-slate-200 px-5">
          <span className="text-base font-semibold tracking-tight">BannerCalc</span>
        </div>
        <nav aria-label="Modul" className="flex flex-col gap-1 p-3">
          {nav.map((item) => {
            const active = item.id === current;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onNavigate(item.id)}
                aria-current={active ? "page" : undefined}
                className={
                  active
                    ? "rounded-md bg-teal-50 px-3 py-2 text-left text-sm font-medium text-teal-800"
                    : "rounded-md px-3 py-2 text-left text-sm text-slate-600 hover:bg-slate-100"
                }
              >
                {item.label}
              </button>
            );
          })}
        </nav>
      </aside>
      <main className="flex-1 overflow-y-auto">{children}</main>
    </div>
  );
}
