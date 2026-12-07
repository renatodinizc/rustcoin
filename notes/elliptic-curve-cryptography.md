# Elliptic curve cryptography, explained simply

To understand elliptic curve cryptography, there are two things I want to explain in simple terms, without getting too technical: finite fields and elliptic curves. Together they explain how elliptic curve cryptography works and why it's so hard to crack.

## Finite fields

The idea is that instead of working with all the real numbers, we work with a fixed set of numbers. Imagine a clock, where every calculation has to stay inside its 24 hours. If you add 13 hours plus 20 hours, you don't get 33 hours. 33 hours doesn't make sense on a clock, so it wraps around and gives you 9.

A finite field works like that clock, except that instead of wrapping around at 24, it wraps around at a number we pick, and we always pick a prime number. The short reason is division. On a 24-hour clock some divisions are impossible: no number of hours, doubled, gives you 1. On a clock with a prime number of hours, every division works, and the math we're about to use needs division.

## Elliptic curves

An elliptic curve is the curve drawn by an equation like y² = x³ + 7. What makes it useful is one specific property: a straight line through it almost always crosses it in exactly three points. When the line is vertical, it crosses in only two points, and we say the third one is "at infinity".

That property gives us a way to add two points. Draw the line through them. The line hits the curve at a third point. Take that third point's mirror image across the horizontal axis, and that's the sum. Adding a point to itself works the same way, using the line that just touches the curve at that point.

The drawing is where this rule comes from, but the rule itself boils down to a few algebra formulas, starting with the slope of the line. Give them two points and they return the sum. No drawing needed.

## Putting the two together

Now we take the elliptic curve and, instead of drawing it with all the real numbers, we compute it on a finite field, so every number wraps around at our prime. The picture changes completely. Instead of a smooth curve you get scattered dots, and it doesn't look like an elliptic curve anymore ([see the plots](https://claude.ai/artifact/VNM5VQKosFxWm62Kvs9hhB)). That's fine. We only needed the shape to find the formulas for adding points, and those formulas still work when the numbers wrap around.

So now we have a set of points and a way to add any two of them to get another point in the set. Now what? Let's see what happens when you add a point to itself over and over.

## Property 1: the results are scrambled

On a straight line like y = x, if you start at (1, 1) and keep adding it to itself, you get (2, 2), then (3, 3), and so on. That's easy to predict. On our curve, nothing like that happens. Here's a real example, y² = x³ + 7 on a clock of 223:

| times added | point |
|---|---|
| 1 | (47, 71) |
| 2 | (36, 111) |
| 3 | (15, 137) |
| 4 | (194, 51) |
| 5 | (126, 96) |

The points jump around with no pattern. Seeing (194, 51) gives you no hint that you're 4 steps in. There's no "higher" or "lower", no "warmer" or "colder", so tricks like a binary search have nothing to work with. You don't even know where to start.

## Property 2: it cycles, and the cycle is astronomically long

If you keep going, you eventually come back to where you started:

| times added | point |
|---|---|
| 20 | (47, 152) |
| 21 | infinity |
| 22 | (47, 71) |

At step 20 you land on the mirror image of the starting point. A point plus its mirror image gives a vertical line, so step 21 is the point at infinity, which works like zero. The starting point plus zero is the starting point again, and the whole sequence repeats.

In this small example the cycle is 21 steps, short enough to try every option. Bitcoin uses a prime with 78 digits, and its cycle is about 10⁷⁷ steps long. Nobody can try them all.

## The trick: easy one way, impossible the other

You might wonder: if nobody can add a point to itself 10⁷⁷ times, how can I? With a shortcut. Add the point to itself to get 2 times it, add that to itself to get 4 times, then 8, 16, 32, and so on. Any number can be built from these doublings, so a few hundred additions reach any step in the cycle, even one that's 70-odd digits long.

Going backward has no such shortcut. Given the final point, the best known methods for finding how many steps it took would need around 10³⁸ operations for Bitcoin.

## Keys

That's the foundation of the cryptography. Everyone agrees on one starting point on the curve. I pick a secret number at random, my private key, and add the starting point to itself that many times, using the doubling shortcut. The result is a point, my public key, which I can share with anyone. Nobody can work out my secret number from it.

In theory, two people could pick the same secret number and end up with the same public key. But there are about 10⁷⁷ possible secret numbers, so if each person picks theirs at random, the chance of two picking the same one is effectively zero. That's also why it has to be random: people who picked memorable numbers instead have had their bitcoin stolen.

## Signatures: proving I know the secret without revealing it

A key pair is only useful if I can prove I own it. If I prove it by handing over my secret number, it's not secret anymore. A signature solves this: it proves I know the secret number without revealing it, and it only works for one specific message.

From here on I'll use short names: G is the agreed starting point, e is my secret number, and P = e·G is my public key ("e·G" means G added to itself e times).

### The pieces

| Name | What it is | Who knows it |
|---|---|---|
| e | my secret number | only me |
| P | my public key, e·G | everyone |
| z | a fingerprint (hash) of the message I'm signing | everyone |
| k | a fresh random number, used for one signature only | only me |
| R and r | the point k·G, and its x coordinate | r is published |
| s | (z + r·e) / k, which mixes the message, the target and my secret | published |

The signature is just two numbers: r and s.

### Signing and checking

To sign, I pick a fresh k, compute R = k·G, keep its x coordinate r, and compute s. I publish r and s next to the message.

To check, anyone takes the message (so z), my public key P and my r and s, and runs a short calculation with them (u = z/s, v = r/s, then u·G + v·P). If the result lands on a point whose x coordinate is r, the signature is valid.

Why it works without anyone knowing e: e is hidden in two places at once, inside P and inside s. When the checker combines them, the two copies cancel out and the result is exactly k·G, my R. The checker only ever sees P and s.

Why nobody can fake it: r is part of the check itself, so a forger who picks their own R changes the very calculation that has to land on it. Making it land requires solving for e, which is the problem nobody knows how to solve.

### The archery analogy

A well-known way to explain this is an archer who wants to prove they can hit any target, without having people set up a new target for every shot. The trick: write the target on the arrow tip before shooting, then hit it. Anyone can X-ray the arrow afterward and see that the target was chosen before the shot, not painted around wherever the arrow landed.

| Archery | Signature |
|---|---|
| being a skilled archer | knowing e |
| the archer's known name and reputation | P, public, used to check every shot |
| choosing a target | choosing k, so R |
| inscribing the target on the arrow tip | r appears inside the check, so the target can't be painted on afterward |
| the reason for shooting | z, the message |
| hitting the target | producing an s that makes the check land on R |

Choosing a target is easy for anyone: anyone can pick a k. Hitting it takes the skill, and that's e. One difference from real archery: for me, every "shot" is a few quick calculations, while for anyone without e it's practically impossible.

### Why k must be fresh every time

k is a one-time mask over e. Without it, s would be z + r·e, and since z, r and s are all public, anyone could solve for e. Using the same k twice is just as bad: comparing the two signatures cancels out e, reveals k, and from k anyone gets e. Sony made this mistake when signing PlayStation 3 software and lost its private key.

So e is generated once and used twice: once to create P, and again inside every s. k is the one created fresh for every signature.

### Example: logging in to GitHub

Uploading my public key to GitHub is handing it my P ahead of time. Keys belong to an algorithm (RSA, Ed25519, ...), not to a website, so the same public key works on any site that accepts that type. Each time I push:

```
  ME                                              GITHUB
  ==                                              ======
  1. open a connection          <------------>    open a connection
     both sides now share a fresh session ID, unique to this connection

  2. z = hash(session ID + "user git, key P")
     fresh k, R = k·G, r, s
     signature (r, s) + P       ------------->    rebuilds z, checks (r, s) against P
                                <-------------    "you're in"

  3. "push to my repo"
     + new commits              ------------->
                                <-------------    "done"
```

GitHub never sees e or k. The session ID is new on every connection, so z is new too, and a recorded signature can't be replayed later.

My Ed25519 key uses a slightly different formula for s than the one above (which is ECDSA, the one Bitcoin uses), but who creates what, and what stays secret, is the same.
