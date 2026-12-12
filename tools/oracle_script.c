// Orákulum s řízením událostmi: porovnání se skriptem (vstupy, zápisy do paměti) proti vlastnímu emulátoru.
// Použití: oracle_script <rom> <skript> <počet cyklů> <krok výpisu>
// Skript: řádky "I cyklus kanál hodnota" | "P cyklus plochý_index hodnota" | "K cyklus kód" (čísla desítkově)
#include <stdio.h>
#include <stdlib.h>
#include "agc_engine.h"
agc_t S;
FILE *rfopen(const char *n, const char *m) { return fopen(n, m); }
typedef struct { long c; char t; long a, b; } Ev;
int main(int argc, char **argv) {
  long n = atol(argv[3]), stride = atol(argv[4]);
  agc_engine_init(&S, argv[1], NULL, 0);
  Ev *ev = malloc(sizeof(Ev) * 200000); long ne = 0;
  FILE *f = fopen(argv[2], "r"); char t; long c, a, b;
  while (fscanf(f, " %c %ld %ld", &t, &c, &a) == 3) { b = 0; if (t != 'K') fscanf(f, "%ld", &b); ev[ne++] = (Ev){c, t, a, b}; }
  long k = 0;
  for (long i = 0; i < n; i++) {
    while (k < ne && ev[k].c == i) {
      if (ev[k].t == 'P') S.Erasable[ev[k].a / 256][ev[k].a % 256] = ev[k].b & 077777;
      else if (ev[k].t == 'I') S.InputChannel[ev[k].a] = ev[k].b;
      else if (ev[k].t == 'K') { S.InputChannel[015] = ev[k].a & 037; S.InterruptRequests[5] = 1; }
      k++;
    }
    agc_engine(&S);
    if (i % stride == 0 || i == n - 1)
      printf("%ld %o %o %o %o %o %o %o %o\n", i, S.Erasable[0][0] & 0177777, S.Erasable[0][1] & 0177777,
             S.Erasable[0][2] & 0177777, S.Erasable[0][5], S.Erasable[0][3], S.Erasable[0][4],
             S.Erasable[0][6], S.Erasable[0][025]);
  }
  return 0;
}
