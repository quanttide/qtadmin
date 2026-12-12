# qtadmin provider：多阶段构建。
# 本服务只做数据面骨架与身份核对；运行时从环境变量读取 API 网关基址（QTADMIN_API_BASE_URL，
# 由 FC 环境变量注入，见 manifests/terraform/fc.tf；派生唯一上游 /qtcloud-auth）。
# 外部依赖只有自有 toolkit（quanttide-auth-toolkit/packages/go）。

FROM golang:1.26-alpine AS build

# 自有 module 走 git 直连，需要 git（alpine 版 go 镜像里没有）
RUN apk add --no-cache git

WORKDIR /src

ARG GOPROXY=https://goproxy.cn,direct
ENV GOPROXY=${GOPROXY}
# 自有 module 标记为 private：代理与校验库对新版本 tag 有收录延迟，返回 404 时
# 代理不会回退 direct、sumdb 也查不到该版本，构建会卡在下载阶段。
# private 让这两处都绕开，直接 git 拉取，并用 go.sum 校验。
ENV GOPRIVATE=github.com/quanttide/*

COPY go.mod go.sum ./
RUN go mod download

COPY . .
RUN CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o /out/qtadmin-server ./cmd/server

FROM alpine:3.20

# ca-certificates：本服务要出网访问 qtcloud-auth（https），alpine 基础镜像不自带根证书，
# 缺了就是 x509 unknown authority，且只在运行时暴露。
RUN apk add --no-cache ca-certificates \
    && addgroup -S app && adduser -S -G app app

COPY --from=build /out/qtadmin-server /usr/local/bin/qtadmin-server

# store 默认路径是相对 cwd 的 "data"：把 cwd 定在 /app 并让 app 用户可写，
# 否则非 root 用户在 / 下建 /data 会 permission denied，实例起来即退出。
WORKDIR /app
RUN mkdir -p /app/data && chown -R app:app /app

USER app
EXPOSE 8080

CMD ["/usr/local/bin/qtadmin-server"]
