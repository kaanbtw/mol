#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_sorted_list_merge(t_list **a, t_list *b, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *a = mk("a", mk("c", 0));
    t_list *b = mk("b", mk("d", 0));
    ft_sorted_list_merge(&a, b, cmp);
    printf("%s %s %s %s\n", (char *)a->data, (char *)a->next->data, (char *)a->next->next->data, (char *)a->next->next->next->data);
    free(a->next->next->next); free(a->next->next); free(a->next); free(a);
    return 0;
}
