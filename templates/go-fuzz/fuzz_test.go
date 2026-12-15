package adapter

import "testing"

func FuzzTarget(f *testing.F) {
	f.Add([]byte{})
	f.Fuzz(func(t *testing.T, data []byte) {
		const maxInputBytes = 2 * 1024 * 1024
		if len(data) > maxInputBytes {
			return
		}
		// Call the upstream parser or protocol boundary here.
	})
}
