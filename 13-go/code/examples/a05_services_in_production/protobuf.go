package main

import "encoding/binary"

// tag says which field comes next, and how its value is stored.
func tag(field, kind uint64) uint64 { return field<<3 | kind }

// encodeOrder writes this message in the format of Protocol Buffers:
//
//	message Order {
//	  int64 id = 1;
//	  string item = 2;
//	}
func encodeOrder(id uint64, item string) []byte {
	b := binary.AppendUvarint(nil, tag(1, 0)) // kind 0: a number
	b = binary.AppendUvarint(b, id)
	b = binary.AppendUvarint(b, tag(2, 2)) // kind 2: a length, then the bytes
	b = binary.AppendUvarint(b, uint64(len(item)))
	return append(b, item...)
}
