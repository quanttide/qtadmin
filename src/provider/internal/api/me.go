package api

import (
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
		identity.WriteHTTPError(w, err)
		return
	}
	WriteJSON(w, user, http.StatusOK)
}
