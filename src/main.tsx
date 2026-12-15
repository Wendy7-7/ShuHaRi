import ReactDOM from "react-dom/client";
import App from "./App";
import ErrorBoundary from "./ErrorBoundary";

// 浏览器里直接打开（npm run dev）时启用模拟后端，方便检查界面；
// 真 Tauri 环境或生产构建不会接管。
async function boot() {
  if (import.meta.env.DEV) {
    const m = await import("./dev-mock");
    m.installDevMock();
  }
  // 不用 StrictMode：避免开发模式双挂载导致终端初始化两次
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <ErrorBoundary>
      <App />
    </ErrorBoundary>,
  );
}
void boot();
