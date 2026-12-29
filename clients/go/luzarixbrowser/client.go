// Package luzarixbrowser is the Go client of Luzarix Browser: it talks to the per-user service `lbd` over the local API
// `lba/1` (docs/reference/api.md). Calls may be made from any goroutine; answers are matched by id, events arrive on a
// channel.
package luzarixbrowser

import (
	"bufio"
	"context"
	"encoding/json"
	"fmt"
	"net"
	"sync"
	"sync/atomic"
)

// maxMessageBytes is the largest message of the API (docs/reference/api.md "Transport").
const maxMessageBytes = 4 << 20

// Event is a notification of the service: Name is the method (`profile.state`), Params its payload.
type Event struct {
	Name   string
	Params json.RawMessage
}

// Decode reads the payload into v.
func (e Event) Decode(v any) error { return json.Unmarshal(e.Params, v) }

type response struct {
	Result json.RawMessage
	Error  *rawError
}

// Client is a session with the service.
type Client struct {
	// Hello is the result of `session.hello`: the chosen version, the service, the methods and events it offers.
	Hello HelloResult

	conn    net.Conn
	writing sync.Mutex
	nextID  atomic.Int64

	mu      sync.Mutex
	pending map[int64]chan response
	closed  bool
	reason  error

	events chan Event
	done   chan struct{}
}

// HelloResult is what `session.hello` answers.
type HelloResult struct {
	Version string   `json:"version"`
	Service string   `json:"service"`
	Client  string   `json:"client"`
	Methods []string `json:"methods"`
	Events  []string `json:"events"`
}

func openClient(conn net.Conn) *Client {
	client := &Client{conn: conn, pending: map[int64]chan response{}, events: make(chan Event, 1024),
		done: make(chan struct{})}
	go client.read()
	return client
}

// Events delivers the events listed at Connect. The channel closes when the session ends; a program that does not read
// it must not list events (a full channel drops the oldest events, never blocks the connection).
func (c *Client) Events() <-chan Event { return c.events }

// Done is closed when the session ended.
func (c *Client) Done() <-chan struct{} { return c.done }

// Err says why the session ended (nil while it runs).
func (c *Client) Err() error {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.reason
}

// Call sends a request and decodes its `result` into result (nil to ignore it). An error answer is an *APIError.
func (c *Client) Call(ctx context.Context, method string, params any, result any) error {
	return c.CallWithID(ctx, method, "", params, result)
}

// CallWithID is Call with a `request_id`: a retry with the same id is answered once (docs/reference/api.md "Envelope").
func (c *Client) CallWithID(ctx context.Context, method, requestID string, params any, result any) error {
	if params == nil {
		params = struct{}{}
	}
	id := c.nextID.Add(1)
	message := map[string]any{"jsonrpc": "2.0", "id": id, "method": method, "params": params}
	if requestID != "" {
		message["request_id"] = requestID
	}
	data, err := json.Marshal(message)
	if err != nil {
		return err
	}
	if len(data) > maxMessageBytes {
		return fmt.Errorf("luzarixbrowser: the request is %d bytes; messages hold at most %d", len(data), maxMessageBytes)
	}
	answer := make(chan response, 1)
	if err := c.register(id, answer); err != nil {
		return err
	}
	defer c.forget(id)
	if err := c.send(append(data, '\n')); err != nil {
		return err
	}
	select {
	case reply := <-answer:
		if reply.Error != nil {
			return apiErrorFrom(reply.Error)
		}
		if result != nil && len(reply.Result) > 0 {
			return json.Unmarshal(reply.Result, result)
		}
		return nil
	case <-ctx.Done():
		return ctx.Err()
	case <-c.done:
		return c.closedError()
	}
}

// Close ends the session; calls still waiting fail with ErrClosed.
func (c *Client) Close() error {
	c.finish(ErrClosed)
	return nil
}

func (c *Client) send(line []byte) error {
	c.writing.Lock()
	defer c.writing.Unlock()
	if _, err := c.conn.Write(line); err != nil {
		c.finish(fmt.Errorf("%w: %v", ErrClosed, err))
		return c.closedError()
	}
	return nil
}

func (c *Client) register(id int64, answer chan response) error {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return c.reason
	}
	c.pending[id] = answer
	return nil
}

func (c *Client) forget(id int64) {
	c.mu.Lock()
	delete(c.pending, id)
	c.mu.Unlock()
}

func (c *Client) closedError() error {
	if reason := c.Err(); reason != nil {
		return reason
	}
	return ErrClosed
}

// finish ends the session once: the connection closes, waiting calls and the events channel are released.
func (c *Client) finish(reason error) {
	c.mu.Lock()
	if c.closed {
		c.mu.Unlock()
		return
	}
	c.closed, c.reason = true, reason
	c.mu.Unlock()
	_ = c.conn.Close()
	close(c.done)
}

// read dispatches the service's lines: answers by id, everything else as events.
func (c *Client) read() {
	defer close(c.events)
	scanner := bufio.NewScanner(c.conn)
	scanner.Buffer(make([]byte, 0, 64<<10), maxMessageBytes+(64<<10))
	for scanner.Scan() {
		line := scanner.Bytes()
		if len(line) == 0 {
			continue
		}
		var message struct {
			ID     *int64          `json:"id"`
			Method string          `json:"method"`
			Params json.RawMessage `json:"params"`
			Result json.RawMessage `json:"result"`
			Error  *rawError       `json:"error"`
		}
		if err := json.Unmarshal(line, &message); err != nil {
			continue
		}
		if message.ID == nil {
			c.deliver(Event{Name: message.Method, Params: append(json.RawMessage(nil), message.Params...)})
			continue
		}
		c.mu.Lock()
		answer := c.pending[*message.ID]
		c.mu.Unlock()
		if answer != nil {
			answer <- response{Result: append(json.RawMessage(nil), message.Result...), Error: message.Error}
		}
	}
	c.finish(fmt.Errorf("%w: the service closed the connection", ErrClosed))
}

// deliver queues an event; when the program does not keep up, the oldest event goes.
func (c *Client) deliver(event Event) {
	for {
		select {
		case c.events <- event:
			return
		default:
			select {
			case <-c.events:
			default:
			}
		}
	}
}
