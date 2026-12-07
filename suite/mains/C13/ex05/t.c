#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *));
void *btree_search_item(t_btree *root, void *data_ref, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static t_btree *mk(void *it){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=0; n->right=0; return n; }
int main(void){
    char *first = "b";
    char *second = "b";
    t_btree *r = mk(first);
    t_btree *a = mk("a");
    t_btree *right = mk(second);
    r->left = a;
    r->right = right;
    printf("%d\n%d\n", btree_search_item(r, "b", cmp) == first, btree_search_item(r, "z", cmp) == 0);
    free(a); free(right); free(r);
    return 0;
}
