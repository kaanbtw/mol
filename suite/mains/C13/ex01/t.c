#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_apply_prefix(t_btree *root, void (*applyf)(void *));
static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=l; n->right=r; return n; }
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *c = mk("c", 0, 0);
    t_btree *b = mk("b", a, c);
    btree_apply_prefix(b, show);
    printf("\n");
    btree_apply_prefix(0, show);
    printf("empty\n");
    free(a); free(c); free(b);
    return 0;
}
