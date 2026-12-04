package calc

import (
	"testing"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestAssertEqual(t *testing.T) {
	assert.Equal(t, 4, Total(3))
}

func TestRequireEqual(t *testing.T) {
	got := Total(3)
	require.Equal(t, 4, got)
}
