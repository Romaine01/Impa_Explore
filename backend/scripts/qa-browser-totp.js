// Isolated browser QA only: derive a code from the visible synthetic setup key.
// Never return, print, or persist the secret or code.
(async () => {
  const keyText = document.querySelector('code[aria-label="Authenticator setup key"]')?.textContent?.trim()
  const input = document.querySelector('#mfa-code')
  if (!keyText || !(input instanceof HTMLInputElement)) return 'setup-key-or-input-missing'
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567'
  let buffer = 0, bits = 0
  const raw = []
  for (const character of keyText) {
    const value = alphabet.indexOf(character)
    if (value < 0) return 'invalid-setup-key'
    buffer = (buffer << 5) | value
    bits += 5
    if (bits >= 8) { bits -= 8; raw.push((buffer >> bits) & 255); buffer &= (1 << bits) - 1 }
  }
  const key = await crypto.subtle.importKey('raw', new Uint8Array(raw), { name: 'HMAC', hash: 'SHA-1' }, false, ['sign'])
  const step = Math.floor(Date.now() / 30000)
  const counter = new ArrayBuffer(8)
  new DataView(counter).setBigUint64(0, BigInt(step))
  const digest = new Uint8Array(await crypto.subtle.sign('HMAC', key, counter))
  const offset = digest[19] & 15
  const code = (((digest[offset] & 127) << 24) | (digest[offset + 1] << 16) | (digest[offset + 2] << 8) | digest[offset + 3]) % 1000000
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, String(code).padStart(6, '0'))
  input.dispatchEvent(new Event('input', { bubbles: true }))
  return 'synthetic-totp-entered'
})()
