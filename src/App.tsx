import { useState } from "react";
import { AppShell, type NavItem } from "./components/AppShell";
import { BackupPage } from "./pages/BackupPage";
import { CalculatorPage } from "./pages/CalculatorPage";
import { DashboardPage } from "./pages/DashboardPage";
import { FinishingPage } from "./pages/FinishingPage";
import { InventoryPage } from "./pages/InventoryPage";
import { MaterialsPage } from "./pages/MaterialsPage";
import { OrdersPage } from "./pages/OrdersPage";
import { ReportsPage } from "./pages/ReportsPage";

type PageId =
  | "calculator"
  | "orders"
  | "inventory"
  | "reports"
  | "dashboard"
  | "materials"
  | "finishing"
  | "backup";

// Hanya modul yang sudah dibangun yang tampil di navigasi.
const NAV: readonly NavItem<PageId>[] = [
  { id: "calculator", label: "Kalkulator" },
  { id: "orders", label: "Pesanan" },
  { id: "inventory", label: "Stok Roll" },
  { id: "reports", label: "Laporan" },
  { id: "dashboard", label: "Dashboard" },
  { id: "materials", label: "Material" },
  { id: "finishing", label: "Finishing" },
  { id: "backup", label: "Backup" },
];

const PAGES: Record<PageId, () => React.JSX.Element> = {
  calculator: CalculatorPage,
  orders: OrdersPage,
  inventory: InventoryPage,
  reports: ReportsPage,
  dashboard: DashboardPage,
  materials: MaterialsPage,
  finishing: FinishingPage,
  backup: BackupPage,
};

export default function App() {
  // Kalkulator adalah layar kerja utama operator, jadi dibuka pertama.
  const [page, setPage] = useState<PageId>("calculator");
  const Page = PAGES[page];

  return (
    <AppShell nav={NAV} current={page} onNavigate={setPage}>
      <Page />
    </AppShell>
  );
}
