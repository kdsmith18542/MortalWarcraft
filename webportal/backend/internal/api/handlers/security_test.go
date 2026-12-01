package handlers

import (
	"net/http"
	"net/http/httptest"
	"testing"

	"mortal-atlas-api/internal/config"

	"github.com/gin-gonic/gin"
)

func TestPurchaseIsDisabled(t *testing.T) {
	gin.SetMode(gin.TestMode)
	h := New(nil, &config.Config{})
	router := gin.New()
	router.POST("/purchase", func(c *gin.Context) {
		c.Set("user_id", 1)
		h.Purchase(c)
	})

	recorder := httptest.NewRecorder()
	request := httptest.NewRequest(http.MethodPost, "/purchase", nil)
	router.ServeHTTP(recorder, request)

	if recorder.Code != http.StatusNotImplemented {
		t.Fatalf("purchase status = %d, want %d", recorder.Code, http.StatusNotImplemented)
	}
}

func TestDiscourseSyncIsDisabled(t *testing.T) {
	gin.SetMode(gin.TestMode)
	h := New(nil, &config.Config{})
	router := gin.New()
	router.POST("/sync", h.DiscourseSync)

	recorder := httptest.NewRecorder()
	request := httptest.NewRequest(http.MethodPost, "/sync", nil)
	router.ServeHTTP(recorder, request)

	if recorder.Code != http.StatusNotImplemented {
		t.Fatalf("Discourse sync status = %d, want %d", recorder.Code, http.StatusNotImplemented)
	}
}
