#include <stdio.h>
#include <stdlib.h>
#include "agc_engine.h"
agc_t S;
FILE *rfopen(const char *n, const char *m) { return fopen(n, m); }
int main(int argc, char **argv) {
  long n = atol(argv[2]);
  agc_engine_init(&S, argv[1], NULL, 0);
  for (long i = 0; i < n; i++) {
    agc_engine(&S);
    printf("%ld %o %o %o %o %o %o %o %o\n", i, S.Erasable[0][0] & 0177777, S.Erasable[0][1] & 0177777,
           S.Erasable[0][2] & 0177777, S.Erasable[0][5], S.Erasable[0][3], S.Erasable[0][4],
           S.Erasable[0][6], S.Erasable[0][025]);
  }
  return 0;
}
