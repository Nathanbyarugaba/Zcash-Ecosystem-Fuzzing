package lightwalletdfuzz

import (
	"bytes"
	"os"
	"path/filepath"
	"strconv"
	"testing"

	"github.com/zcash/lightwalletd/frontend"
	"github.com/zcash/lightwalletd/parser"
	"github.com/zcash/lightwalletd/walletrpc"
	"google.golang.org/grpc/mem"
	"google.golang.org/protobuf/proto"
)

const maxFuzzInputBytes = 4 << 20

type messageFactory func() proto.Message

func protobufFactories() []messageFactory {
	return []messageFactory{
		func() proto.Message { return &walletrpc.AddressList{} },
		func() proto.Message { return &walletrpc.BlockRange{} },
		func() proto.Message { return &walletrpc.GetAddressUtxosArg{} },
		func() proto.Message { return &walletrpc.GetMempoolTxRequest{} },
		func() proto.Message { return &walletrpc.TransparentAddressBlockFilter{} },
		func() proto.Message { return &walletrpc.BlockID{} },
		func() proto.Message { return &walletrpc.TxFilter{} },
		func() proto.Message { return &walletrpc.RawTransaction{} },
		func() proto.Message { return &walletrpc.CompactBlock{} },
		func() proto.Message { return &walletrpc.GetSubtreeRootsArg{} },
	}
}

func addProtoSeed(f *testing.F, message proto.Message) {
	encoded, err := proto.Marshal(message)
	if err != nil {
		f.Fatalf("marshal fuzz seed: %v", err)
	}
	f.Add(encoded)
}

// FuzzLightwalletdProtobuf exercises the public protobuf/gRPC boundary without
// starting a server. BoundedCodec must reject excessive repeated fields before
// protobuf allocates them, while successful decodes must remain equivalent to
// the standard protobuf representation after canonical re-encoding.
func FuzzLightwalletdProtobuf(f *testing.F) {
	addProtoSeed(f, &walletrpc.AddressList{Addresses: []string{"zs1synthetic"}})
	addProtoSeed(f, &walletrpc.BlockRange{
		Start:     &walletrpc.BlockID{Height: 1},
		End:       &walletrpc.BlockID{Height: 2},
		PoolTypes: []walletrpc.PoolType{walletrpc.PoolType_SAPLING, walletrpc.PoolType_ORCHARD},
	})
	addProtoSeed(f, &walletrpc.GetAddressUtxosArg{Addresses: []string{"t1synthetic"}, StartHeight: 1, MaxEntries: 10})
	addProtoSeed(f, &walletrpc.GetMempoolTxRequest{
		ExcludeTxidSuffixes: [][]byte{bytes.Repeat([]byte{0x11}, 4)},
		PoolTypes:           []walletrpc.PoolType{walletrpc.PoolType_TRANSPARENT},
	})
	addProtoSeed(f, &walletrpc.TransparentAddressBlockFilter{
		Address: "t1synthetic",
		Range:   &walletrpc.BlockRange{Start: &walletrpc.BlockID{Height: 1}, End: &walletrpc.BlockID{Height: 2}},
	})
	addProtoSeed(f, &walletrpc.CompactBlock{
		Height: 1,
		Hash:   bytes.Repeat([]byte{0x22}, 32),
		Vtx:    []*walletrpc.CompactTx{{Index: 0, Txid: bytes.Repeat([]byte{0x33}, 32)}},
	})

	f.Fuzz(func(t *testing.T, data []byte) {
		if len(data) > maxFuzzInputBytes {
			return
		}

		codec := frontend.NewBoundedCodec()
		for _, newMessage := range protobufFactories() {
			decoded := newMessage()
			err := codec.Unmarshal(mem.BufferSlice{mem.SliceBuffer(data)}, decoded)
			if err != nil {
				continue
			}

			encoded, err := proto.Marshal(decoded)
			if err != nil {
				t.Fatalf("bounded decode result must marshal: %v", err)
			}
			canonical := newMessage()
			if err := proto.Unmarshal(encoded, canonical); err != nil {
				t.Fatalf("canonical protobuf must decode: %v", err)
			}
			if !proto.Equal(decoded, canonical) {
				t.Fatal("bounded protobuf decode changed after canonical round trip")
			}
		}
	})
}

// FuzzLightwalletdBlockParser covers the raw Zcash block parser used before
// lightwalletd constructs compact blocks. A successful parse must be
// deterministic and safe to project into the public CompactBlock protobuf.
func FuzzLightwalletdBlockParser(f *testing.F) {
	addPublicBlockSeeds(f)

	f.Fuzz(func(t *testing.T, data []byte) {
		if len(data) > maxFuzzInputBytes {
			return
		}

		first := parser.NewBlock()
		firstRest, firstErr := first.ParseFromSlice(data)
		second := parser.NewBlock()
		secondRest, secondErr := second.ParseFromSlice(data)

		if (firstErr == nil) != (secondErr == nil) {
			t.Fatal("block parsing result is not deterministic")
		}
		if firstErr != nil {
			return
		}
		if !bytes.Equal(firstRest, secondRest) {
			t.Fatal("block parser consumed a different prefix on repeat execution")
		}
		if len(firstRest) > len(data) {
			t.Fatal("block parser returned an invalid remainder")
		}

		firstCompact := first.ToCompact()
		secondCompact := second.ToCompact()
		if !proto.Equal(firstCompact, secondCompact) {
			t.Fatal("compact block projection is not deterministic")
		}
		if _, err := proto.Marshal(firstCompact); err != nil {
			t.Fatalf("compact block projection must marshal: %v", err)
		}
	})
}

// addPublicBlockSeeds reuses the upstream repository's small public parser
// fixtures when the adapter is run with LIGHTWALLETD_ROOT. Files are read only
// while registering native-fuzz seeds, never inside a fuzz iteration.
func addPublicBlockSeeds(f *testing.F) {
	root := os.Getenv("LIGHTWALLETD_ROOT")
	if root == "" {
		return
	}
	for index := 0; index < 4; index++ {
		path := filepath.Join(root, "testdata", "corpus", "block"+strconv.Itoa(index))
		data, err := os.ReadFile(path)
		if err == nil && len(data) <= maxFuzzInputBytes {
			f.Add(data)
		}
	}
}
