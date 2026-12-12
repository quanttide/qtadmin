package api

import (
	"errors"
	"net/http"

	"github.com/quanttide/quanttide-auth-toolkit/packages/go/pkg/identity"
)

// MeHandler GET /me：返回当前登录人的账号信息。
// 身份判定不本地化，一律以身份云为准（回查 /userinfo，走 toolkit 的 pkg/identity）。
type MeHandler struct {
	Auth *identity.Client
}

func NewMeHandler(auth *identity.Client) *MeHandler { return &MeHandler{Auth: auth} }

func (h *MeHandler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	user, err := h.Auth.UserInfo(r.Context(), r.Header.Get("Authorization"))
	if err != nil {
		writeAuthError(w, err)
		return
	}
	WriteJSON(w, user, http.StatusOK)
}

// writeAuthError 是本服务对外的失败口径：
// 已撤销 / 已过期给专门错误码（用户该去重建令牌），其余无效凭据给 authorization_required，
// 身份云故障一律 502 且不放行。
func writeAuthError(w http.ResponseWriter, err error) {
	switch {
	case errors.Is(err, identity.ErrTokenRevoked):
		WriteError(w, "token_revoked", "令牌已撤销，请重新创建", http.StatusUnauthorized)
	case errors.Is(err, identity.ErrTokenExpired):
		WriteError(w, "token_expired", "令牌已过期，请重新创建", http.StatusUnauthorized)
	case errors.Is(err, identity.ErrUnauthorized):
		WriteError(w, "authorization_required", "authorization required", http.StatusUnauthorized)
	default:
		WriteError(w, "auth_upstream_unavailable", "auth upstream unavailable", http.StatusBadGateway)
	}
}
