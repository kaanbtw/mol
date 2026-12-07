#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
int btree_level_count(t_btree *root);
static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=l; n->right=r; return n; }
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *c = mk("c", 0, 0);
    t_btree *b = mk("b", a, c);
    printf("%d\n%d\n%d\n", btree_level_count(0), btree_level_count(a), btree_level_count(b));
    free(a); free(c); free(b);
    return 0;
}
