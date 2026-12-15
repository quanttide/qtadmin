package config

import (
	"encoding/json"
	"fmt"
	"os"

	"github.com/quanttide/quanttide-auth-toolkit/packages/go/pkg/identity"

	"github.com/quanttide/qtadmin-provider/internal/store"
)

type Config struct {
	// APIBaseURL 是 API 网关基址（QTADMIN_API_BASE_URL），派生唯一上游：身份云 = <base>/qtcloud-auth
	APIBaseURL string        `json:"api_base_url"`
	Server     ServerConfig  `json:"server"`
	Store      store.Config  `json:"store"`
	Log        LogConfig     `json:"log"`
	Connect    ConnectConfig `json:"connect"`
}

type ConnectConfig struct {
	LarkAppID     string `json:"lark_app_id"`
	LarkAppSecret string `json:"lark_app_secret"`
	SMTPHost      string `json:"smtp_host"`
	SMTPPort      string `json:"smtp_port"`
	SMTPUser      string `json:"smtp_user"`
	SMTPPass      string `json:"smtp_pass"`
}

type ServerConfig struct {
	Addr string `json:"addr"`
}

type LogConfig struct {
	Level  string `json:"level"`
	Format string `json:"format"`
}

func Load(path string) (*Config, error) {
	cfg := &Config{
		APIBaseURL: "https://api.quanttide.com",
		Server:     ServerConfig{Addr: ":8000"},
		Store: store.Config{
			Driver: "file",
			Path:   "data",
		},
		Log: LogConfig{Level: "info", Format: "text"},
	}

	if path != "" {
		data, err := os.ReadFile(path)
		if err != nil {
			return nil, fmt.Errorf("read config: %w", err)
		}
		if err := json.Unmarshal(data, cfg); err != nil {
			return nil, fmt.Errorf("parse config: %w", err)
		}
	}

	if v := os.Getenv("QTADMIN_ADDR"); v != "" {
		cfg.Server.Addr = v
	} else if v := os.Getenv("ADDR"); v != "" {
		cfg.Server.Addr = v
	}
	if v := os.Getenv("QTADMIN_API_BASE_URL"); v != "" {
		cfg.APIBaseURL = v
	}
	if v := os.Getenv("QTADMIN_STORE_DRIVER"); v != "" {
		cfg.Store.Driver = v
	} else if v := os.Getenv("STORE_DRIVER"); v != "" {
		cfg.Store.Driver = v
	}
	if v := os.Getenv("QTADMIN_STORE_PATH"); v != "" {
		cfg.Store.Path = v
	} else if v := os.Getenv("STORE_PATH"); v != "" {
		cfg.Store.Path = v
	}
	if v := os.Getenv("QTADMIN_LOG_LEVEL"); v != "" {
		cfg.Log.Level = v
	} else if v := os.Getenv("LOG_LEVEL"); v != "" {
		cfg.Log.Level = v
	}
	if v := os.Getenv("QTADMIN_LOG_FORMAT"); v != "" {
		cfg.Log.Format = v
	} else if v := os.Getenv("LOG_FORMAT"); v != "" {
		cfg.Log.Format = v
	}

	return cfg, nil
}

// AuthBase 身份云上游基址（qtcloud-auth，本服务唯一允许的上游依赖）。
func (c *Config) AuthBase() string { return identity.AuthBaseURL(c.APIBaseURL) }
