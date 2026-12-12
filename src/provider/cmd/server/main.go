package main

import (
	"context"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/quanttide/qtadmin-provider/internal/api"
	"github.com/quanttide/qtadmin-provider/internal/config"
	"github.com/quanttide/qtadmin-provider/internal/store"
	"github.com/quanttide/quanttide-auth-toolkit/packages/go/pkg/identity"
)

// qtadmin provider 壳：服务骨架（config/store/health/日志/优雅关闭）。
//
// 领域 handler 已拆分迁移至各产品线仓库 examples/：
//   - human（employees/departments/positions/qtrecurit）→ qtcloud-human/examples/human-api/
//   - connect（rules/notifications）→ qtcloud-connect/examples/connect-api/
//   - course（qtclass courses/schedules/enrollments）→ qtcloud-course/examples/course-api/
//   - asset（qtcloud resources）→ qtcloud-asset/examples/asset-api/
//   - data（qtdata datasets）→ qtdata/examples/dataset-api/
//   - consult（qtconsult projects）→ qtconsult/examples/consult-api/
//
// 恢复领域服务时：从对应 examples/ 引入 handler 与 model，在下方注册路由。
func main() {
	cfgPath := os.Getenv("CONFIG_PATH")
	cfg, err := config.Load(cfgPath)
	if err != nil {
		slog.Error("failed to load config", "error", err)
		os.Exit(1)
	}

	setupLogger(cfg.Log)
	slog.Info("config loaded", "addr", cfg.Server.Addr, "store", cfg.Store, "auth", cfg.AuthBase())

	st, err := store.New(cfg.Store)
	if err != nil {
		slog.Error("failed to initialize store", "error", err)
		os.Exit(1)
	}
	defer st.Close()
	slog.Info("store initialized", "driver", cfg.Store.Driver, "path", cfg.Store.Path)

	mux := buildRouter(cfg)

	handler := loggingMiddleware(mux)

	srv := &http.Server{Addr: cfg.Server.Addr, Handler: handler}

	go func() {
		slog.Info("listening", "addr", cfg.Server.Addr)
		if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			slog.Error("server error", "error", err)
			os.Exit(1)
		}
	}()

	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	slog.Info("shutting down")
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	srv.Shutdown(ctx)
}

// buildRouter 组装路由：只保留服务骨架与身份转发。
// 身份判定不本地化，一律以身份云为准（/me 回查 /userinfo，走 toolkit 的 pkg/identity）。
func buildRouter(cfg *config.Config) *http.ServeMux {
	// toolkit 默认客户端超时 5 秒。容器冷启动时首次 TLS 握手到身份云就可能吃掉它，
	// 表现为冷启动后第一个 /me 给 502 auth_upstream_unavailable（实测 2026-12-12 首次上线）。
	// 放到 15 秒留余量；暖机后的请求仍在毫秒级。
	auth := identity.New(cfg.AuthBase())
	auth.HTTPClient = &http.Client{Timeout: 15 * time.Second}
	meHandler := api.NewMeHandler(auth)

	mux := http.NewServeMux()

	// Health：公开、不校验身份
	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("ok\n"))
	})

	// 身份（唯一上游：qtcloud-auth）
	mux.HandleFunc("GET /me", meHandler.ServeHTTP)

	// 领域路由注册点（恢复时从 examples/ 引入 handler）

	return mux
}

func setupLogger(lc config.LogConfig) {
	var level slog.Level
	switch lc.Level {
	case "debug":
		level = slog.LevelDebug
	case "info":
		level = slog.LevelInfo
	case "warn":
		level = slog.LevelWarn
	case "error":
		level = slog.LevelError
	default:
		level = slog.LevelInfo
	}

	opts := &slog.HandlerOptions{Level: level}

	var h slog.Handler
	if lc.Format == "json" {
		h = slog.NewJSONHandler(os.Stdout, opts)
	} else {
		h = slog.NewTextHandler(os.Stdout, opts)
	}
	slog.SetDefault(slog.New(h))
}

func loggingMiddleware(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		slog.Info("request", "method", r.Method, "path", r.URL.Path)
		next.ServeHTTP(w, r)
		slog.Info("response", "method", r.Method, "path", r.URL.Path, "duration", time.Since(start))
	})
}
